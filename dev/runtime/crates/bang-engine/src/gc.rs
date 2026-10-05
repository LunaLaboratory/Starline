//! Mark-Sweep GC ヒープと JS値表現。
//! JSValue のうち文字列・オブジェクトはヒープ上に管理し、ルート (VMスタック・環境) から
//! 到達性で回収する。

use std::collections::BTreeMap;

/// GC管理下のJS値。Str/Obj はヒープインデックス。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Str(u32),
    Obj(u32),
    Builtin(Builtin),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    ConsoleLog,
}

enum Cell {
    Str(String),
    Obj(BTreeMap<String, Value>),
}

struct GcCell {
    marked: bool,
    val: Cell,
}

pub struct Heap {
    cells: Vec<Option<GcCell>>,
}

impl Heap {
    pub fn new() -> Self {
        Self { cells: Vec::new() }
    }

    pub fn alloc_str(&mut self, s: &str) -> Value {
        self.alloc(Cell::Str(s.to_string()))
    }

    pub fn alloc_obj(&mut self, fields: BTreeMap<String, Value>) -> Value {
        self.alloc(Cell::Obj(fields))
    }

    fn alloc(&mut self, val: Cell) -> Value {
        let idx = self
            .cells
            .iter()
            .position(|c| c.is_none())
            .unwrap_or_else(|| {
                self.cells.push(None);
                self.cells.len() - 1
            });
        let is_str = matches!(val, Cell::Str(_));
        self.cells[idx] = Some(GcCell { marked: false, val });
        if is_str {
            Value::Str(idx as u32)
        } else {
            Value::Obj(idx as u32)
        }
    }

    pub fn get_str(&self, v: &Value) -> Option<&str> {
        match v {
            Value::Str(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Str(s), .. }) => Some(s),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn get_obj(&self, v: &Value) -> Option<&BTreeMap<String, Value>> {
        match v {
            Value::Obj(i) => match &self.cells[*i as usize] {
                Some(GcCell { val: Cell::Obj(m), .. }) => Some(m),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn mark_value(&mut self, v: &Value) {
        match v {
            Value::Str(i) | Value::Obj(i) => {
                if let Some(cell) = &mut self.cells[*i as usize] {
                    if cell.marked {
                        return;
                    }
                    cell.marked = true;
                    if let Cell::Obj(fields) = &cell.val {
                        let refs: Vec<Value> = fields.values().cloned().collect();
                        for r in refs {
                            self.mark_value(&r);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn sweep(&mut self) {
        for cell in self.cells.iter_mut() {
            match cell {
                Some(c) if c.marked => c.marked = false,
                Some(_) => *cell = None,
                None => {}
            }
        }
    }

    pub fn live_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_sweep_keeps_reachable() {
        let mut heap = Heap::new();
        let keep = heap.alloc_str("keep");
        let _drop = heap.alloc_str("drop");
        heap.mark_value(&keep);
        heap.sweep();
        assert_eq!(heap.live_count(), 1);
        assert_eq!(heap.get_str(&keep), Some("keep"));
    }
}
