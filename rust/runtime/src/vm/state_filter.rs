use super::*;
use crate::model::{StringId, TableRange};

struct Wanted {
    value: Value,
    cost: usize,
    len: usize,
    is_ascii: bool,
}

fn bytes(values: Values<'_>, id: StringId) -> Option<&[u8]> {
    match values.arena.dynamic_str_span(id) {
        Some((start, end)) => values.arena.text_bytes().get(start..end),
        None => values.string(id).ok().map(str::as_bytes),
    }
}

impl Machine<'_, '_> {
    #[inline(never)]
    pub(super) fn filter_or_each(
        &mut self,
        op: u8,
        f: ExprId,
        source: Value,
        initial: Value,
        locals: std::ops::Range<usize>,
        outer: &[Value],
        offset: usize,
        depth: usize,
    ) -> Result<Value> {
        if op == 1
            && let Some(kept) = self.filter_by_state(f, source, offset)
        {
            return self.arena.list(&kept);
        }
        self.each(op, f, source, initial, locals, outer, offset, depth)
    }

    #[inline(never)]
    pub(super) fn filter_by_state(
        &mut self,
        f: ExprId,
        source: Value,
        item: usize,
    ) -> Option<Vec<Value>> {
        use Instruction::{Binary, Field, Local, Slot};
        let Value::List(list) = source else {
            return None;
        };
        let program = &self.document.program;
        let body = program
            .expressions
            .get(f.0 as usize)?
            .slice(&program.instructions)?;
        let (local, field, slot) = match *body {
            [Local(local), Slot(slot), Binary(5)] => (local, None, slot),
            [Local(local), Field(field), Slot(slot), Binary(5)] => (local, Some(field), slot),
            _ => return None,
        };
        if usize::from(local) != item || self.budget.is_enforced() {
            return None;
        }
        let wanted = self.wanted(slot)?;
        let count = list.count as usize;
        let base = self.arena.dynamic_list_base(list, count);
        let budget = self.budget.slice();
        let (mut left, mut kept, mut place) = (budget, vec![], None);
        for i in 0..count {
            let row = match base {
                Some(base) => self.arena.item_direct(base + i),
                None => *self.values().list(list).ok()?.get(i)?,
            };
            let value = match field {
                Some(field) => self.row_field(row, field, &mut place)?,
                None => row,
            };
            let (equal, cost) = self.equals(value, &wanted)?;
            left = left.checked_sub(cost + wanted.cost + 2)?;
            if equal {
                kept.push(row);
            }
        }
        self.reads.extend(std::iter::repeat_n(slot, count));
        self.budget.consume(budget - left);
        Some(kept)
    }

    fn wanted(&self, slot: SlotId) -> Option<Wanted> {
        let value = *self.slots.get(slot.0 as usize)?;
        let text = match value {
            Value::String(id) => bytes(self.values(), id)?,
            _ => &[],
        };
        Some(Wanted {
            value,
            cost: self.value_cost(value, false).ok()?,
            len: text.len(),
            is_ascii: text.is_ascii(),
        })
    }

    #[inline(always)]
    fn row_field(
        &mut self,
        row: Value,
        field: StringId,
        place: &mut Option<(TableRange, u32)>,
    ) -> Option<Value> {
        let Value::Record(record) = row else {
            return None;
        };
        let constants = &self.document.constants;
        let Some((keys, values)) = self.arena.dynamic_record_parts(record) else {
            return self
                .arena
                .lookup_record_field(constants, record, field)
                .ok();
        };
        let at = match *place {
            Some((shape, at)) if shape == keys => at,
            _ => {
                let at = self.arena.resolve_field_pos(constants, keys, field).ok()?;
                *place = Some((keys, at));
                at
            }
        };
        self.arena.item_at(values, at)
    }

    #[inline(always)]
    fn equals(&mut self, value: Value, wanted: &Wanted) -> Option<(bool, usize)> {
        match (value, wanted.value) {
            (Value::Int(a), Value::Int(b)) => Some((a == b, 0)),
            (Value::String(a), Value::String(b)) => {
                let values = self.values();
                let text = bytes(values, a)?;
                let same = a == b || text.len() == wanted.len && bytes(values, b) == Some(text);
                let equal = same
                    || !(wanted.is_ascii && text.is_ascii())
                        && values.equivalent(value, wanted.value).ok()?;
                Some((equal, text.len() >> 5))
            }
            _ => {
                let cost = self.value_cost(value, false).ok()?;
                match binary(&self.document.constants, self.arena, 5, value, wanted.value) {
                    Ok(Value::Bool(equal)) => Some((equal, cost)),
                    _ => None,
                }
            }
        }
    }
}
