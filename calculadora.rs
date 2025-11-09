use std::env;
use std::process;

enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
}

impl Operator {
    fn parse(op_str: &str) -> Result<Self, &'static str> {
        match op_str {
            "+" => Ok(Operator::Add),
            "-" => Ok(Operator::Subtract),
            "*" => Ok(Operator::Multiply),
            "/" => Ok(Operator::Divide),
            "%" => Ok(Operator::Modulo),
            "^" => Ok(Operator::Power),
            _ => Err("Operador inválido. Use +, -, *, /, %, o ^."),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Uso: cargo run -- <número1> <operador> <número2>");
        eprintln!("Operadores soportados: +, -, *, /, %, ^");
        process::exit(1);
    }

    let num1 = parse_number(&args[1]);
    let operator = match Operator::parse(&args[2]) {
        Ok(op) => op,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };
    let num2 = parse_number(&args[3]);

    let result = calculate(num1, operator, num2);

    println!("Resultado de {} {} {}: {}", num1, args[2], num2, result);
}

fn parse_number(num_str: &str) -> f64 {
    match num_str.parse::<f64>() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: El argumento '{}' no es un número válido.", num_str);
            process::exit(1);
        }
    }
}

fn calculate(num1: f64, operator: Operator, num2: f64) -> f64 {
    match operator {
        Operator::Add => num1 + num2,
        Operator::Subtract => num1 - num2,
        Operator::Multiply => num1 * num2,
        Operator::Divide => {
            if num2 == 0.0 {
                eprintln!("Error: ¡División por cero no permitida!");
                process::exit(1);
            }
            num1 / num2
        }
        Operator::Modulo => {
            num1.rem_euclid(num2)
        }
        Operator::Power => {
            num1.powf(num2)
        }
    }
}