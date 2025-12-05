use std::fmt;
use crate::{ArrayOfIntExpr, IntExpr, VarDeclItem};

#[derive(Debug, Clone, Default)]
pub struct VariableExtractor{
    extracted_variables: Vec<VariableData>,
}

impl VariableExtractor{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn extract_variable_data(&mut self, vars: Vec<&VarDeclItem>) {
        for v in vars {
            match v {
                &VarDeclItem::IntInRange { ref id, lb, ub, ref annos, .. } => {
                    if annos.iter().any(|a| a.id.starts_with("output")) {
                        self.extracted_variables.push(VariableData {
                            name: id.clone(),
                            identifiers: None,
                            lb: Some(lb),
                            ub: Some(ub),
                        });
                    }
                }

                &VarDeclItem::ArrayOfInt { ref id, ref annos, ref array_expr, .. } => {
                    if annos.iter().any(|a| a.id.starts_with("output")) {
                        let mut ids: Vec<String> = Vec::new();

                        if let Some(ArrayOfIntExpr::Array(ref items)) = array_expr.as_ref() {
                            for item in items.iter() {
                                match item {
                                    IntExpr::VarParIdentifier(name) => ids.push(name.clone()),
                                    IntExpr::Int(i) => ids.push(i.to_string()),
                                }
                            }
                        } else if let Some(ArrayOfIntExpr::VarParIdentifier(name)) = array_expr.as_ref() {
                            // the whole array is a reference to another array variable
                            ids.push(name.clone());
                        }

                        self.extracted_variables.push(VariableData {
                            name: id.clone(),
                            identifiers: Some(ids),
                            lb: None,
                            ub: None,
                        });
                    }
                }

                // ignore other variable kinds
                _ => {}
            }
        }

        println!("{:?}", self.extracted_variables);
    }
}

#[derive(Debug, Clone, Default)]
pub struct VariableData {
    name: String,
    identifiers: Option<Vec<String>>,
    lb: Option<i128>,
    ub: Option<i128>
}

impl VariableData{
    pub fn new() -> Self {
        Self::default()
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn identifiers(&self) -> &Option<Vec<String>> {
        &self.identifiers
    }

    pub fn lb(&self) -> Option<i128> {
        self.lb
    }

    pub fn ub(&self) -> Option<i128> {
        self.ub
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn set_identifiers(&mut self, identifiers: Option<Vec<String>>) {
        self.identifiers = identifiers;
    }

    pub fn set_lb(&mut self, lb: Option<i128>) {
        self.lb = lb;
    }

    pub fn set_ub(&mut self, ub: Option<i128>) {
        self.ub = ub;
    }
}

impl fmt::Display for VariableData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VariableData {{ name: \"{}\", ", self.name)?;
        match &self.identifiers {
            Some(ids) => {
                write!(f, "identifiers: [")?;
                for (i, id) in ids.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "\"{}\"", id)?;
                }
                write!(f, "], ")?;
            }
            None => {
                write!(f, "identifiers: None, ")?;
            }
        }
        match self.lb {
            Some(lb) => write!(f, "lb: {}, ", lb)?,
            None => write!(f, "lb: None, ")?,
        }
        match self.ub {
            Some(ub) => write!(f, "ub: {}", ub)?,
            None => write!(f, "ub: None")?,
        }
        write!(f, " }}")
    }
}

impl fmt::Display for VariableExtractor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "VariableExtractor [")?;
        for v in &self.extracted_variables {
            writeln!(f, "  {},", v)?;
        }
        write!(f, "]")
    }
}