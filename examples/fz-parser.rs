// use anyhow::Result;
// use clap::Parser;
// use flatzinc::Stmt;
// use log::error;
// use std::path::PathBuf;
//
// /// flatzinc parser
// #[derive(Parser, Debug)]
// #[clap(name = "fz-parser")]
// struct Opt {
//     /// Input in flatzinc format
//     #[clap(short = 'i', long = "input")]
//     file: PathBuf,
// }
//
// fn main() {
//     if let Err(err) = run() {
//         error!("Error: {:?}", err);
//         std::process::exit(1);
//     }
// }
// fn run() -> Result<()> {
//     env_logger::builder().format_timestamp(None).init();
//
//     let opt = Opt::parse();
//     let buf = std::fs::read_to_string(opt.file)?;
//     for line in buf.lines() {
//         match <Stmt as std::str::FromStr>::from_str(line) {
//             Ok(result) => println!("{:#?}", result),
//             Err(e) => {
//                 error!("Failed to parse flatzinc statement:\n{}", e);
//             }
//         }
//     }
//     Ok(())
// }

// File: `examples/fz-parser.rs`
use anyhow::Result;
use clap::Parser;
use flatzinc::{Expr, Stmt};
use log::error;
use std::path::PathBuf;
use flatzinc::constraints_exctractor::ConstraintExtractor;
use flatzinc::Expr::ArrayOfBool;
use flatzinc::variable_extractor::VariableExtractor;

/// flatzinc parser
#[derive(Parser, Debug)]
#[clap(name = "fz-parser")]
struct Opt {
    /// Input in flatzinc format
    #[clap(short = 'i', long = "input")]
    file: PathBuf,
}

fn main() {
    if let Err(err) = run() {
        error!("Error: {:?}", err);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    env_logger::builder().format_timestamp(None).init();

    let opt = Opt::parse();

    // parse all statements into a Vec<Stmt>
    let stmts = parse_stmts(opt.file)?;

    // collect constraint statements (as references)
    let constraints: Vec<_> = stmts
        .iter()
        .filter_map(|s| match s {
            Stmt::Constraint(ci) => Some(ci),
            _ => None,
        })
        .collect();

    let mut const_extractor = ConstraintExtractor::new();
    const_extractor.extract_constraint_data(constraints);

    let variables: Vec<_> = stmts.iter()
        .filter_map(|s| match s {
            Stmt::Variable(vdi) => Some(vdi),
            _ => None,
        })
        .collect();

    let mut variable_extractor = VariableExtractor::new();
    variable_extractor.extract_variable_data(variables);


    // now `constraints` is a Vec<&ConstraintItem> you can inspect/use
    // for c in &constraints {
    //     for expr in &c.exprs {
    //         if let Expr::ArrayOfBool(items) = expr {
    //             println!("{:#?}", items);
    //         }
    //     }
    //
    // }

    // if you need owned constraint objects, consume `stmts`:
    // let owned_constraints: Vec<_> = stmts.into_iter().filter_map(|s| {
    //     if let Stmt::Constraint(ci) = s { Some(ci) } else { None }
    // }).collect();

    Ok(())
}

fn parse_stmts(path: PathBuf) -> Result<Vec<Stmt>> {
    let buf = std::fs::read_to_string(path)?;
    let mut stmts = Vec::new();
    for line in buf.lines() {
        match line.parse::<Stmt>() {
            Ok(s) => stmts.push(s),
            Err(e) => error!("Failed to parse flatzinc statement: {}", e),
        }
    }
    Ok(stmts)
}
