use super::{limit_tests::page, *};
use crate::{
    binary::Constants,
    document::Instruction::*,
    host::Hosts,
    model::StringId,
    session::{Input, packet},
};

const MAP: u8 = 0;
const FILTER: u8 = 1;
const STATE: Instruction = Slot(SlotId(0));
const EQUAL: Instruction = Binary(5);

fn constants() -> Constants<'static> {
    Constants::from_strings(vec!["n", "other"])
}

fn comparing(body: Vec<Instruction>) -> Document<'static> {
    Document {
        constants: constants(),
        ..page(vec![body])
    }
}

fn by_item() -> Document<'static> {
    comparing(vec![Local(0), STATE, EQUAL])
}

fn by_field(name: u32) -> Document<'static> {
    comparing(vec![Local(0), Field(StringId(name)), STATE, EQUAL])
}

fn record(arena: &mut Arena, names: &[u32], values: &[Value]) -> Value {
    let names: Vec<_> = names.iter().map(|&name| StringId(name)).collect();
    arena.record(&constants(), &names, values).unwrap()
}

fn on<T>(
    doc: &Document<'_>,
    arena: &mut Arena,
    wanted: Value,
    budget: &mut Budget,
    work: impl FnOnce(&mut Machine<'_, '_>) -> T,
) -> (T, Vec<SlotId>) {
    let mut reads = vec![];
    let answer = work(&mut Machine {
        document: doc,
        arena,
        trust: Trust::App,
        hosts: &Hosts::resolve(doc, &[]).unwrap(),
        slots: &[wanted],
        budget,
        reads: &mut reads,
        stack: &mut vec![],
    });
    (answer, reads)
}

fn is_handled(
    doc: &Document<'_>,
    arena: &mut Arena,
    rows: Value,
    wanted: Value,
    mut budget: Budget,
) -> bool {
    on(doc, arena, wanted, &mut budget, |machine| {
        machine.filter_by_state(ExprId(0), rows, 0).is_some()
    })
    .0
}

fn items(arena: &Arena, list: Value) -> Vec<Value> {
    let Value::List(range) = list else { panic!() };
    let constants = &constants();
    Values { constants, arena }.list(range).unwrap().to_vec()
}

fn filter(
    doc: &Document<'_>,
    arena: &mut Arena,
    rows: Value,
    wanted: Value,
    outer: &[Value],
    budget: impl Fn() -> Budget,
) -> Result<Vec<Value>> {
    let [(answers, seen), (kept, left)] = [MAP, FILTER].map(|op| {
        let mut budget = budget();
        let (value, reads) = on(doc, arena, wanted, &mut budget, |machine| {
            machine.filter_or_each(
                op,
                ExprId(0),
                rows,
                Value::Null,
                0..0,
                outer,
                outer.len(),
                0,
            )
        });
        (value, (reads, budget.expression, budget.work))
    });
    assert_eq!(left, seen, "{:?} {wanted:?}", doc.program.instructions);
    let answers = match answers {
        Ok(answers) => items(arena, answers),
        Err(error) => {
            assert_eq!(
                kept,
                Err(error.clone()),
                "{:?} {wanted:?}",
                doc.program.instructions
            );
            return Err(error);
        }
    };
    let kept = items(arena, kept.unwrap());
    let rows = items(arena, rows).into_iter().zip(answers);
    let expected: Vec<_> = rows
        .filter_map(|(row, answer)| (answer == Value::Bool(true)).then_some(row))
        .collect();
    assert_eq!(format!("{kept:?}"), format!("{expected:?}"), "{wanted:?}");
    Ok(kept)
}

fn budget() -> Budget {
    Budget {
        expression: 4_000_000,
        ..Budget::for_trust(Trust::App)
    }
}

#[test]
fn a_filter_by_state_compares_every_kind_of_value_like_the_general_loop() {
    let mut arena = Arena::default();
    let long = "a".repeat(16 << 10);
    let other_long = format!("{}b", &long[1..]);
    let texts = [
        "", "n", "1", "anna", "anna", "Anna", "é", "e\u{301}", "K", "\u{212a}",
    ];
    let mut kinds = vec![
        Value::Null,
        Value::Bool(false),
        Value::Bool(true),
        Value::Int(0),
        Value::Int(1),
        Value::Double(1.0),
        Value::Double(0.5),
        Value::Double(f64::NAN),
        Value::String(StringId(0)),
    ];
    for text in texts.into_iter().chain([&*long, &long, &other_long]) {
        kinds.push(arena.string(text.into()).unwrap());
    }
    for n in [1, 1, 2] {
        kinds.push(arena.list(&[Value::Int(n)]).unwrap());
        kinds.push(record(&mut arena, &[0], &[Value::Int(n)]));
    }
    let mut records = vec![record(&mut arena, &[], &[])];
    for &kind in &kinds {
        records.push(record(&mut arena, &[0], &[kind]));
        records.push(record(&mut arena, &[1, 0], &[Value::Null, kind]));
        records.push(record(&mut arena, &[1], &[kind]));
    }
    let mixed = [&records[..], &kinds, &records].concat();
    let [plain, records, mixed] =
        [kinds.clone(), records, mixed].map(|rows| arena.list(&rows).unwrap());
    let (by_item, by_field) = (by_item(), by_field(0));
    for wanted in kinds {
        filter(&by_item, &mut arena, plain, wanted, &[], budget).unwrap();
        filter(&by_field, &mut arena, records, wanted, &[], budget).unwrap();
        filter(&by_field, &mut arena, mixed, wanted, &[], budget).unwrap();
    }
}

#[test]
fn a_filter_by_state_keeps_equal_numbers_and_texts_in_any_form() {
    let mut arena = Arena::default();
    let [one_letter, two_letters, plain, kelvin, k] =
        ["é", "e\u{301}", "e", "\u{212a}", "K"].map(|text| arena.string(text.into()).unwrap());
    let (int, double, not_a_number) = (Value::Int(1), Value::Double(1.0), Value::Double(f64::NAN));
    for (rows, wanted, expected) in [
        (
            vec![one_letter, plain, two_letters],
            one_letter,
            vec![one_letter, two_letters],
        ),
        (vec![kelvin, plain, k], k, vec![kelvin, k]),
        (
            vec![int, double, Value::Bool(true), k],
            int,
            vec![int, double],
        ),
        (
            vec![Value::Null, Value::Int(0), Value::Bool(false)],
            Value::Null,
            vec![Value::Null],
        ),
        (vec![not_a_number, int], not_a_number, vec![]),
        (vec![], int, vec![]),
    ] {
        let rows = arena.list(&rows).unwrap();
        assert_eq!(
            filter(&by_item(), &mut arena, rows, wanted, &[], budget),
            Ok(expected)
        );
    }
}

#[test]
fn a_filter_by_state_ends_at_the_same_instruction() {
    let mut arena = Arena::default();
    let long = "a text of more than thirty-two bytes";
    let texts =
        [long, "short", &long.repeat(3), long].map(|text| arena.string(text.into()).unwrap());
    let (rows, wanted) = (arena.list(&texts).unwrap(), texts[0]);
    let whole = 4 * (1 + 2) + 1 + 3 + 1;
    for limit in 0..=whole + 1 {
        let short = || Budget {
            expression: limit,
            ..budget()
        };
        let kept = filter(&by_item(), &mut arena, rows, wanted, &[], short);
        let expected = Error::Limit("instruction limit");
        assert_eq!(
            kept,
            if limit < whole {
                Err(expected)
            } else {
                Ok(vec![texts[0], texts[3]])
            }
        );
        for floor in [None, Some(5)] {
            let frame = || Budget {
                expression: 100_000,
                work: limit,
                action_floor: floor,
                ..Budget::frame()
            };
            let kept = filter(&by_item(), &mut arena, rows, wanted, &[], frame);
            assert_eq!(kept.is_ok(), limit >= whole + floor.unwrap_or(0));
        }
    }
    let rows = arena.list(&[Value::Int(1); 200]).unwrap();
    let late = || Budget {
        expression: 100_000,
        deadline: Some(Instant::now() - Duration::from_secs(1)),
        ..Budget::frame()
    };
    let kept = filter(&by_item(), &mut arena, rows, Value::Int(1), &[], late);
    assert_eq!(kept, Err(Error::Limit("evaluation time")));
}

#[test]
fn a_filter_by_state_leaves_other_rows_and_comparisons_to_the_general_loop() {
    let mut arena = Arena::default();
    let (one, two) = (Value::Int(1), Value::Int(2));
    let named = record(&mut arena, &[0], &[one]);
    let nameless = record(&mut arena, &[], &[]);
    let [rows, mixed] =
        [[named, nameless, named], [named, named, one]].map(|rows| arena.list(&rows).unwrap());
    let by_item = by_item();
    let by_field = by_field(0);
    assert!(is_handled(&by_item, &mut arena, rows, one, budget()));
    assert!(is_handled(&by_item, &mut arena, mixed, one, budget()));
    assert!(is_handled(&by_field, &mut arena, rows, one, budget()));
    assert!(!is_handled(&by_field, &mut arena, mixed, one, budget()));
    let frame = Budget {
        expression: 100_000,
        ..Budget::frame()
    };
    assert!(!is_handled(&by_field, &mut arena, rows, one, frame));
    for (expression, expected) in [(5, false), (6, true)] {
        let short = Budget {
            expression,
            ..budget()
        };
        assert_eq!(
            is_handled(&by_field, &mut arena, rows, one, short),
            expected
        );
    }
    for body in [
        vec![Local(0), STATE, Binary(6)],
        vec![Local(0), STATE, Binary(9)],
        vec![Local(0), Push(one), EQUAL],
        vec![Local(0), Field(StringId(0)), Push(one), EQUAL],
        vec![Local(1), STATE, EQUAL],
        vec![STATE, Local(0), EQUAL],
    ] {
        assert!(!is_handled(
            &comparing(body),
            &mut arena,
            rows,
            one,
            budget()
        ));
    }
    let rows = arena.list(&[one, two, one]).unwrap();
    for (local, kept) in [(0, vec![one, two, one]), (1, vec![two]), (2, vec![one])] {
        let doc = comparing(vec![Local(local), STATE, EQUAL]);
        assert_eq!(
            filter(&doc, &mut arena, rows, two, &[two], budget),
            Ok(kept)
        );
    }
}

#[test]
fn a_filter_by_state_finds_fields_in_packed_rows() {
    fn text(bytes: &mut Vec<u8>, text: &str) {
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(text.bytes());
    }
    fn head(bytes: &mut Vec<u8>, tag: u8, count: u32) {
        bytes.push(tag);
        bytes.extend(count.to_le_bytes());
    }
    let mut bytes = b"LPI1".to_vec();
    for count in [1, 1, 1, 256] {
        head(&mut bytes, 6, count);
    }
    for i in 0..256i64 {
        head(&mut bytes, 7, 2);
        text(&mut bytes, "n");
        bytes.push(3);
        bytes.extend((i % 3).to_le_bytes());
        text(&mut bytes, "other");
        bytes.push(5);
        text(&mut bytes, if i % 4 == 0 { "мир" } else { "peace" });
    }
    let kept = packet::page(&bytes, |root| {
        let Input::List(&[Input::List(&[Input::List(&[rows])])]) = root else {
            panic!()
        };
        let mut arena = Arena::default();
        let rows = rows.value(&constants(), &mut arena).unwrap();
        assert!(arena.chunk_count() > 0);
        let word = arena.string("мир".into()).unwrap();
        [(0, Value::Int(2)), (1, word), (0, word)].map(|(field, wanted)| {
            let doc = by_field(field);
            assert!(is_handled(&doc, &mut arena, rows, wanted, budget()));
            filter(&doc, &mut arena, rows, wanted, &[], budget)
                .unwrap()
                .len()
        })
    });
    assert_eq!(kept, Some([85, 64, 0]));
}
