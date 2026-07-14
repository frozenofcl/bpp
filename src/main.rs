use std::env;
use std::fs;
use std::path::Path;
use std::process;
use bpp::parser::Parser;
use bpp::token::Span;
use bpp::error::{Diagnostic, ErrorCode};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    let command = &args[1];
    match command.as_str() {
        "new" => {
            if args.len() < 3 {
                println!("Error: Please specify a project name.");
                println!("Usage: bpp new <project_name>");
                process::exit(1);
            }
            create_new_project(&args[2]);
        }
        "ast" | "run" | "build" | "mir" => {
            if args.len() < 3 {
                println!("Error: Please specify a B++ source file.");
                println!("Usage: bpp {} <file.bpp>", command);
                process::exit(1);
            }
            process_file(command, &args[2]);
        }
        "help" | "--help" | "-h" => {
            print_usage();
        }
        _ => {
            println!("Error: Unknown command '{}'", command);
            print_usage();
            process::exit(1);
        }
    }
}

fn print_usage() {
    println!("B++ Compiler Toolchain v0.1");
    println!("Usage:");
    println!("  bpp new <project_name>   Create a new B++ project skeleton");
    println!("  bpp ast <file.bpp>       Parse file and print its Abstract Syntax Tree (AST)");
    println!("  bpp run <file.bpp>       Run a B++ file (currently parses and validates)");
    println!("  bpp build <file.bpp>     Compile a B++ file to native executable (currently parses)");
    println!("  bpp mir <file.bpp>       Parse, typecheck, and print lowered MIR basic blocks");
}

fn create_new_project(name: &str) {
    let path = Path::new(name);
    if path.exists() {
        println!("Error: Directory '{}' already exists.", name);
        process::exit(1);
    }

    // Create directories
    fs::create_dir_all(path.join("src")).unwrap();

    // Create src/main.bpp
    let main_bpp = r#"// Welcome to B++!
// Write what you want - not how to do it.

fn main() {
    println("Hello, B++!")
}
"#;
    fs::write(path.join("src/main.bpp"), main_bpp).unwrap();

    // Create README.md
    let readme = format!(
        "# {}\n\nCreated using `bpp new`. Run with `bpp run src/main.bpp`.\n",
        name
    );
    fs::write(path.join("README.md"), readme).unwrap();

    println!("Created B++ project '{}' successfully!", name);
}

fn process_file(command: &str, filepath: &str) {
    let path = Path::new(filepath);
    if !path.exists() {
        println!("Error: File '{}' not found.", filepath);
        process::exit(1);
    }

    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            println!("Error: Could not read file '{}': {}", filepath, e);
            process::exit(1);
        }
    };

    let mut parser = Parser::new(&source);
    match parser.parse_program() {
        Ok(program) => {
            if command == "ast" {
                println!("{:#?}", program);
            } else {
                // Lower AST to HIR (performs Intent-First Query Desugaring)
                let mut hir_program = bpp::lowering::lower_program(&program);

                // Run Symbol Scoping and Type Checking on HIR
                let mut checker = bpp::typecheck::TypeChecker::new(filepath.to_string(), source.clone());
                match checker.check(&mut hir_program) {
                    Ok(_) => {
                        println!("File '{}' parsed and type-checked successfully! No errors.", filepath);
                        if command == "run" {
                            println!("Executing program (dry run)... Done.");
                        } else if command == "build" {
                            println!("Compiling program (dry run)... Done.");
                        } else if command == "mir" {
                            match bpp::mir_lower::MirLowerer::lower_program(&hir_program) {
                                Ok(mir_program) => {
                                    println!("File '{}' lowered to MIR successfully:", filepath);
                                    for (name, body) in mir_program.functions {
                                        println!("\nfn {}() {{", name);
                                        for (local, ty) in &body.locals {
                                            println!("    let {}: {:?}", local, ty);
                                        }
                                        println!();
                                        for (bb_idx, bb) in body.basic_blocks.iter().enumerate() {
                                            println!("  bb{}:", bb_idx);
                                            for stmt in &bb.statements {
                                                println!("    {}", stmt);
                                            }
                                            if let Some(term) = &bb.terminator {
                                                println!("    {}", term);
                                            } else {
                                                println!("    (no terminator);");
                                            }
                                        }
                                        println!("}}");
                                    }
                                }
                                Err(err) => {
                                    eprintln!("Error lowering to MIR: {}", err);
                                    process::exit(1);
                                }
                            }
                        }
                    }
                    Err(diagnostic) => {
                        eprintln!("{}", diagnostic.render(&source));
                        process::exit(1);
                    }
                }
            }
        }
        Err(err_msg) => {
            // Parse custom parser error message:
            // "Error at line {}, col {}: Expected {}, found '{}'"
            let diagnostic = parse_and_build_diagnostic(&err_msg, filepath, &source);
            eprintln!("{}", diagnostic.render(&source));
            process::exit(1);
        }
    }
}

fn parse_and_build_diagnostic(err_msg: &str, file_path: &str, source: &str) -> Diagnostic {
    // Attempt to extract line and column
    // e.g. "Error at line 4, col 5: Expected assign, found 'Identifier'"
    let mut line = 1;
    let mut column = 1;
    let mut details = err_msg.to_string();

    if err_msg.starts_with("Error at line ") {
        if let Some(comma_idx) = err_msg.find(",") {
            let line_part = &err_msg["Error at line ".len()..comma_idx];
            if let Ok(l) = line_part.parse::<usize>() {
                line = l;
            }
            if let Some(colon_idx) = err_msg.find(":") {
                let col_part = &err_msg[comma_idx + ", col ".len()..colon_idx];
                if let Ok(c) = col_part.parse::<usize>() {
                    column = c;
                }
                details = err_msg[colon_idx + 2..].to_string();
            }
        }
    }

    // Determine the span of the error in source
    let source_lines: Vec<&str> = source.lines().collect();
    let start_offset = if line <= source_lines.len() {
        let mut offset = 0;
        for i in 0..(line - 1) {
            offset += source_lines[i].len() + 1; // +1 for newline character
        }
        offset + (column - 1)
    } else {
        source.len()
    };
    
    // Scan word/token end
    let mut end_offset = start_offset;
    let chars: Vec<char> = source.chars().collect();
    if start_offset < chars.len() {
        let c = chars[start_offset];
        if c.is_alphanumeric() || c == '_' {
            while end_offset < chars.len() && (chars[end_offset].is_alphanumeric() || chars[end_offset] == '_') {
                end_offset += 1;
            }
        } else {
            end_offset += 1;
        }
    }

    let span = Span::new(start_offset, end_offset, line, column);

    // Build the mentoring response based on the message
    let why: String;
    let fix_hint: String;
    let mut suggestion = None;

    if details.contains("Expected ") {
        why = format!(
            "The compiler encountered an unexpected token structure.\nB++ has a clean, predictable grammar designed for humans and AI.\nHere, the parser failed to recognize this code: {}",
            details
        );
        fix_hint = "Double-check the syntax rules in B++.\nEnsure brackets, braces, and commas are properly closed and formatted.".to_string();
    } else {
        why = format!("The compiler failed to parse the source file at this location:\n  {}", details);
        fix_hint = "Ensure variables are correctly formatted and all statements conform to the B++ spec.".to_string();
    }

    // Attempt to make a simple code suggestion if we can fetch the line
    if line <= source_lines.len() {
        let original_line = source_lines[line - 1].to_string();
        // Check if error is missing semicolon (we don't use it, but check for other simple errors)
        // If we want to offer an auto-fix, we can suggest changing the line.
        // For example, if it expected 'fn' but got something else, we could suggest adding it.
        // Let's keep it simple for now, but demonstrate the Suggestion architecture:
        if details.contains("Expected close brace") {
            let mut suggested = original_line.clone();
            suggested.push_str(" }");
            suggestion = Some((line, original_line, suggested));
        }
    }

    let mut diag = Diagnostic::new(
        ErrorCode::E0001,
        "Syntax Error in B++ source file",
        file_path,
        why,
        fix_hint
    ).with_label(span, details, true);

    if let Some((l, orig, sugg)) = suggestion {
        diag = diag.with_suggestion(l, orig, sugg);
    }

    diag
}
