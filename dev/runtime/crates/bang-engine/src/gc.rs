//! Mark-Sweep GC ヒープと JS値表現。
//! JSValue のうち文字列・オブジェクト・関数はヒープ上に管理し、ルート (VMスタック・
/// フレーム環境・グローバル環境) から到達性で回収する。

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::vm::{Env, Op};

/// GC管理下のJS値。Str/Obj/Func はヒープインデックス。
/// StrHost は Host ABI 境界専用 (GC管理外) のRust側文字列。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Str(u32),
    Obj(u32),
    Func(u32),
    Builtin(Builtin),
    StrHost(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    ConsoleLog,
}

impl Builtin {
    pub fn module(&self) -> &'static str {
        match self {
            Builtin::ConsoleLog => "console",
        }
    }

    pub fn operation(&self) -> &'static str {
        match self {
            Builtin::ConsoleLog => "log",
        }
    }
}

/// ユーザー関数。クロージャは生成時のスコープ連鎖 (innermost → globals) を保持する。
#[derive(Debug)]
pub struct FuncData {
    pub name: String,
    pub params: Vec<String>,
    pub code: Rc<Vec<Op>>,
    pub env: Vec<Env>,
}

enum Cell {
    Str(String),
    Obj(BTreeMap<String, Value>),
    Func(Rc<FuncData>),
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

    pub fn alloc_func(&mut self, f: Rc<FuncData>) -> Value {
        self.alloc(Cell::Func(f))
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
        let v = match &val {
            Cell::Str(_) => Value::Str(idx as u32),
            Cell::Obj(_) => Value::Obj(idx as u32),
            Cell::Func(_) => Value::Func(idx as u32),
        };
        self.cells[idx] = Some(GcCell { marked: false, val });
        v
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

    pub fn get_func(&self, v: &Value) -> Option<Rc<FuncData>> {
        match v {
            Value::Func(i) => match &self.cells[*i as usize] {
                Some(GcCell {
                    val: Cell::Func(f),
                    ..
                }) => Some(f.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn mark_value(&mut self, v: &Value) {
        match v {
            Value::Str(i) | Value::Obj(i) | Value::Func(i) => {
                if let Some(cell) = &mut self.cells[*i as usize] {
                    if cell.marked {
                        return;
                    }
                    cell.marked = true;
                    match &cell.val {
                        Cell::Obj(fields) => {
                            let refs: Vec<Value> = fields.values().cloned().collect();
                            for r in refs {
                                self.mark_value(&r);
                            }
                        }
                        Cell::Func(f) => {
                            let refs: Vec<Value> = f
                                .env
                                .iter()
                                .flat_map(|env| env.borrow().values().cloned().collect::<Vec<_>>())
                                .collect();
                            for r in refs {
                                self.mark_value(&r);
                            }
                        }
                        Cell::Str(_) => {}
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
