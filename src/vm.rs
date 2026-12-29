use crate::bytecode::{BytecodeModule, Op};
use crate::error::CplError;
use std::collections::HashMap;
use std::fmt;

/// Runtime value in the CPL VM.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Real(f64),
    Bool(bool),
    Str(String),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(v) => write!(f, "{v}"),
            Value::Real(v) => write!(f, "{v}"),
            Value::Bool(v) => write!(f, "{v}"),
            Value::Str(s) => write!(f, "{s}"),
        }
    }
}

struct CallFrame {
    return_ip: usize,
    scope_depth: usize,
    valof_depth: usize,
}

struct ValofFrame {
    scope_depth: usize,
    exit_ip: usize,
}

/// Deterministic stack VM for CPL bytecode.
pub struct Vm {
    stack: Vec<Value>,
    scopes: Vec<HashMap<String, Value>>,
    call_frames: Vec<CallFrame>,
    valof_frames: Vec<ValofFrame>,
    output: String,
    max_steps: usize,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            scopes: vec![HashMap::new()],
            call_frames: Vec::new(),
            valof_frames: Vec::new(),
            output: String::new(),
            max_steps: 2_000_000,
        }
    }

    pub fn execute(&mut self, module: &BytecodeModule) -> Result<String, CplError> {
        let mut ip = 0usize;
        let mut steps = 0usize;

        while ip < module.code.len() {
            steps += 1;
            if steps > self.max_steps {
                return Err(CplError::Runtime {
                    msg: "execution step limit exceeded (possible infinite loop)".to_string(),
                });
            }

            match &module.code[ip] {
                Op::PushInt(v) => self.stack.push(Value::Int(*v)),
                Op::PushReal(v) => self.stack.push(Value::Real(*v)),
                Op::PushBool(v) => self.stack.push(Value::Bool(*v)),
                Op::PushStr(s) => self.stack.push(Value::Str(s.clone())),
                Op::Load(name) => {
                    let val = self.lookup(name)?;
                    self.stack.push(val);
                }
                Op::Define(name) => {
                    let val = self.pop()?;
                    if let Some(top) = self.scopes.last_mut() {
                        top.insert(name.clone(), val);
                    }
                }
                Op::Store(name) => {
                    let val = self.pop()?;
                    self.assign(name, val)?;
                }
                Op::EnterScope => self.scopes.push(HashMap::new()),
                Op::ExitScope => {
                    if self.scopes.len() > 1 {
                        self.scopes.pop();
                    }
                }
                Op::Neg => {
                    let v = self.pop()?;
                    match v {
                        Value::Int(i) => self.stack.push(Value::Int(-i)),
                        Value::Real(r) => self.stack.push(Value::Real(-r)),
                        _ => {
                            return Err(CplError::Runtime {
                                msg: format!("cannot negate {v}"),
                            })
                        }
                    }
                }
                Op::Not => {
                    let v = self.pop()?;
                    self.stack.push(Value::Bool(!as_bool(&v)?));
                }
                Op::Add => self.bin_num(|a, b| a + b, |a, b| a + b)?,
                Op::Sub => self.bin_num(|a, b| a - b, |a, b| a - b)?,
                Op::Mul => self.bin_num(|a, b| a * b, |a, b| a * b)?,
                Op::Div => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    match (a, b) {
                        (Value::Int(_), Value::Int(0)) => {
                            return Err(CplError::Runtime {
                                msg: "division by zero".to_string(),
                            })
                        }
                        (Value::Int(x), Value::Int(y)) => self.stack.push(Value::Int(x / y)),
                        (Value::Real(x), Value::Real(y)) => self.stack.push(Value::Real(x / y)),
                        (Value::Int(x), Value::Real(y)) => {
                            self.stack.push(Value::Real((x as f64) / y))
                        }
                        (Value::Real(x), Value::Int(y)) => {
                            self.stack.push(Value::Real(x / (y as f64)))
                        }
                        _ => {
                            return Err(CplError::Runtime {
                                msg: "invalid operands for '/'".to_string(),
                            })
                        }
                    }
                }
                Op::Mod => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    match (a, b) {
                        (Value::Int(_), Value::Int(0)) => {
                            return Err(CplError::Runtime {
                                msg: "modulo by zero".to_string(),
                            })
                        }
                        (Value::Int(x), Value::Int(y)) => self.stack.push(Value::Int(x % y)),
                        _ => {
                            return Err(CplError::Runtime {
                                msg: "'mod' requires integer operands".to_string(),
                            })
                        }
                    }
                }
                Op::Eq => self.bin_cmp(|a, b| a == b, |a, b| a == b, true)?,
                Op::Ne => self.bin_cmp(|a, b| a != b, |a, b| a != b, false)?,
                Op::Lt => self.bin_ord(|a, b| a < b, |a, b| a < b)?,
                Op::Le => self.bin_ord(|a, b| a <= b, |a, b| a <= b)?,
                Op::Gt => self.bin_ord(|a, b| a > b, |a, b| a > b)?,
                Op::Ge => self.bin_ord(|a, b| a >= b, |a, b| a >= b)?,
                Op::Jump(target) => {
                    ip = *target;
                    continue;
                }
                Op::JumpIfFalse(target) => {
                    let cond = self.pop()?;
                    if !as_bool(&cond)? {
                        ip = *target;
                        continue;
                    }
                }
                Op::Call { name, argc } => {
                    let meta = module.functions.get(name).ok_or_else(|| CplError::Runtime {
                        msg: format!("undefined function '{name}'"),
                    })?;
                    if *argc != meta.params.len() {
                        return Err(CplError::Runtime {
                            msg: format!(
                                "function '{name}' expects {} args, got {argc}",
                                meta.params.len()
                            ),
                        });
                    }
                    let mut arg_vals = Vec::with_capacity(*argc);
                    for _ in 0..*argc {
                        arg_vals.push(self.pop()?);
                    }
                    arg_vals.reverse();

                    self.call_frames.push(CallFrame {
                        return_ip: ip + 1,
                        scope_depth: self.scopes.len(),
                        valof_depth: self.valof_frames.len(),
                    });
                    let mut fn_scope = HashMap::new();
                    for (p, v) in meta.params.iter().zip(arg_vals.into_iter()) {
                        fn_scope.insert(p.clone(), v);
                    }
                    self.scopes.push(fn_scope);
                    ip = meta.entry_ip;
                    continue;
                }
                Op::Return => {
                    let frame = self.call_frames.pop().ok_or_else(|| CplError::Runtime {
                        msg: "return outside of function".to_string(),
                    })?;
                    while self.scopes.len() > frame.scope_depth {
                        self.scopes.pop();
                    }
                    while self.valof_frames.len() > frame.valof_depth {
                        self.valof_frames.pop();
                    }
                    ip = frame.return_ip;
                    continue;
                }
                Op::ValofEnter => {
                    let exit_ip = find_matching_valof_exit(&module.code, ip + 1)?;
                    self.valof_frames.push(ValofFrame {
                        scope_depth: self.scopes.len(),
                        exit_ip,
                    });
                    self.scopes.push(HashMap::new());
                }
                Op::ValofReturn => {
                    let vf = self.valof_frames.pop().ok_or_else(|| CplError::Runtime {
                        msg: "'result is' executed outside valof".to_string(),
                    })?;
                    while self.scopes.len() > vf.scope_depth {
                        self.scopes.pop();
                    }
                    ip = vf.exit_ip;
                    continue;
                }
                Op::Write | Op::WriteS => {
                    let v = self.pop()?;
                    self.output.push_str(&v.to_string());
                }
                Op::Newline => {
                    self.output.push('\n');
                }
                Op::Pop => {
                    self.pop()?;
                }
                Op::Halt => break,
            }
            ip += 1;
        }

        Ok(self.output.clone())
    }

    fn pop(&mut self) -> Result<Value, CplError> {
        self.stack.pop().ok_or_else(|| CplError::Runtime {
            msg: "VM stack underflow".to_string(),
        })
    }

    fn lookup(&self, name: &str) -> Result<Value, CplError> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Ok(v.clone());
            }
        }
        Err(CplError::Runtime {
            msg: format!("undefined variable '{name}'"),
        })
    }

    fn assign(&mut self, name: &str, val: Value) -> Result<(), CplError> {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), val);
                return Ok(());
            }
        }
        Err(CplError::Runtime {
            msg: format!("undefined variable '{name}'"),
        })
    }

    fn bin_num(
        &mut self,
        fi: fn(i64, i64) -> i64,
        fr: fn(f64, f64) -> f64,
    ) -> Result<(), CplError> {
        let b = self.pop()?;
        let a = self.pop()?;
        match (a, b) {
            (Value::Int(x), Value::Int(y)) => self.stack.push(Value::Int(fi(x, y))),
            (Value::Real(x), Value::Real(y)) => self.stack.push(Value::Real(fr(x, y))),
            (Value::Int(x), Value::Real(y)) => self.stack.push(Value::Real(fr(x as f64, y))),
            (Value::Real(x), Value::Int(y)) => self.stack.push(Value::Real(fr(x, y as f64))),
            (x, y) => {
                return Err(CplError::Runtime {
                    msg: format!("invalid numeric operands: {x} and {y}"),
                })
            }
        }
        Ok(())
    }

    fn bin_cmp(
        &mut self,
        fi: fn(i64, i64) -> bool,
        fr: fn(f64, f64) -> bool,
        is_eq: bool,
    ) -> Result<(), CplError> {
        let b = self.pop()?;
        let a = self.pop()?;
        let res = match (a, b) {
            (Value::Int(x), Value::Int(y)) => fi(x, y),
            (Value::Real(x), Value::Real(y)) => fr(x, y),
            (Value::Int(x), Value::Real(y)) => fr(x as f64, y),
            (Value::Real(x), Value::Int(y)) => fr(x, y as f64),
            (Value::Bool(x), Value::Bool(y)) => {
                if is_eq {
                    x == y
                } else {
                    x != y
                }
            }
            (Value::Str(x), Value::Str(y)) => {
                if is_eq {
                    x == y
                } else {
                    x != y
                }
            }
            (x, y) => {
                return Err(CplError::Runtime {
                    msg: format!("cannot compare {x} and {y}"),
                })
            }
        };
        self.stack.push(Value::Bool(res));
        Ok(())
    }

    fn bin_ord(
        &mut self,
        fi: fn(i64, i64) -> bool,
        fr: fn(f64, f64) -> bool,
    ) -> Result<(), CplError> {
        let b = self.pop()?;
        let a = self.pop()?;
        let res = match (a, b) {
            (Value::Int(x), Value::Int(y)) => fi(x, y),
            (Value::Real(x), Value::Real(y)) => fr(x, y),
            (Value::Int(x), Value::Real(y)) => fr(x as f64, y),
            (Value::Real(x), Value::Int(y)) => fr(x, y as f64),
            (x, y) => {
                return Err(CplError::Runtime {
                    msg: format!("cannot order {x} and {y}"),
                })
            }
        };
        self.stack.push(Value::Bool(res));
        Ok(())
    }
}

fn as_bool(v: &Value) -> Result<bool, CplError> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::Int(i) => Ok(*i != 0),
        _ => Err(CplError::Runtime {
            msg: format!("expected boolean, got {v}"),
        }),
    }
}

fn find_matching_valof_exit(code: &[Op], start_ip: usize) -> Result<usize, CplError> {
    let mut depth = 1usize;
    let mut i = start_ip;
    while i < code.len() {
        match &code[i] {
            Op::ValofEnter => depth += 1,
            Op::ValofReturn => {
                // Only the trailing fallback ValofReturn closes the ValofEnter block;
                // user `result is` statements also emit ValofReturn, so we scan for
                // the matching block end by tracking nested ValofEnter/PushInt(0)+ValofReturn.
                if i > 0 && matches!(code[i - 1], Op::PushInt(0)) {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(i + 1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err(CplError::Runtime {
        msg: "malformed valof block in bytecode".to_string(),
    })
}

pub fn execute(module: &BytecodeModule) -> Result<String, CplError> {
    Vm::new().execute(module)
}
