use std::fmt;
use crate::{ConstraintItem, Expr};

#[derive(Debug, Clone, Default)]
pub struct ConstraintExtractor {
    extracted_constraints: Vec<ConstraintData>,
}

impl ConstraintExtractor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn extract_constraint_data(&mut self, constraints: Vec<&ConstraintItem>) {
        for c in constraints {
            let mut constraint_data = ConstraintData::new();
            constraint_data.set_expr_type(c.id.to_string());
            for expr in &c.exprs {

                println!("{:?}", expr);

                match expr {
                    Expr::ArrayOfBool(vars) => {
                        let mut ids: Vec<String> = Vec::new();
                        self.push_ids_from(vars, &mut ids);
                        constraint_data.set_involved_vars_id(ids);
                    }
                    Expr::ArrayOfInt(vars) => {
                        let mut ids: Vec<String> = Vec::new();
                        self.push_ids_from(vars, &mut ids);
                        constraint_data.set_involved_vars_id(ids);
                    }
                    Expr::ArrayOfFloat(vars) => {
                        let mut ids: Vec<String> = Vec::new();
                        self.push_ids_from(vars, &mut ids);
                        constraint_data.set_involved_vars_id(ids);
                    }
                    Expr::Int(v) => {
                        constraint_data.set_value(Value::Int(*v));
                    }
                    Expr::Float(f) => {
                        constraint_data.set_value(Value::Float(*f));
                    }
                    Expr::Bool(b) => {
                        constraint_data.set_value(Value::Bool(*b));
                    }
                    _ => {
                        //consciously saliently ignore
                    }
                }
            }
            self.extracted_constraints.push(constraint_data.clone());
            println!("{}", constraint_data);
        }
    }

    fn push_ids_from<T: fmt::Debug>(&self, vars: &[T], ids: &mut Vec<String>) {
        for v in vars {
            let s = format!("{:?}", v);
            match (s.find('"'), s.rfind('"')) {
                (Some(first), Some(last)) if first < last => {
                    ids.push(s[first + 1..last].to_string());
                }
                _ => {
                    panic!("expected quoted inner name in `{}` when extracting ids", s);
                }
            }
        }
    }

    pub fn extracted_constraints(&self) -> &Vec<ConstraintData> {
        &self.extracted_constraints
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i128),
    Float(f64),
    Bool(bool),
}

#[derive(Debug, Clone, Default)]
pub struct ConstraintData {
    expr_type: String,
    involved_vars_id: Vec<String>,
    value: Option<Value>,
}

impl ConstraintData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn expr_type(&self) -> &str {
        &self.expr_type
    }

    pub fn involved_vars_id(&self) -> &Vec<String> {
        &self.involved_vars_id
    }

    pub fn value(&self) -> Option<&Value> {
        self.value.as_ref()
    }

    pub fn set_expr_type(&mut self, expr_type: String) {
        self.expr_type = expr_type;
    }

    pub fn set_involved_vars_id(&mut self, involved_vars_id: Vec<String>) {
        self.involved_vars_id = involved_vars_id;
    }

    pub fn set_value(&mut self, value: Value) {
        self.value = Some(value);
    }

    pub fn clear_value(&mut self) {
        self.value = None;
    }

    pub fn as_int(&self) -> Option<i128> {
        match self.value.as_ref() {
            Some(Value::Int(i)) => Some(*i),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self.value.as_ref() {
            Some(Value::Float(f)) => Some(*f),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self.value.as_ref() {
            Some(Value::Bool(b)) => Some(*b),
            _ => None,
        }
    }
}


impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(i) => write!(f, "Int({})", i),
            Value::Float(fl) => write!(f, "Float({})", fl),
            Value::Bool(b) => write!(f, "Bool({})", b),
        }
    }
}

impl fmt::Display for ConstraintData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids = self
            .involved_vars_id
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let value_str = match &self.value {
            Some(v) => format!("{}", v),
            None => "None".to_string(),
        };
        write!(
            f,
            "ConstraintData {{ expr_type: {}, involved_vars_id: [{}], value: {} }}",
            self.expr_type, ids, value_str
        )
    }
}
