// accepts "12+3/4*2-1" -> o/p 12.5

use std::io;

#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Op(char),
}

impl Token {
    fn is_op(&self) -> bool {
        match self {
            Token::Op(_) => true,
            _ => false,
        }
    }
    fn precedence(&self) -> i8 {
        match self {
            Token::Op('+') | Token::Op('-') => 1,
            Token::Op('/') | Token::Op('*') => 2,
            _ => 0,
        }
    }
}

pub fn calculator() {
    // let operator_precedence: HashMap<char, i8> =
    //     HashMap::from([('+', 1), ('-', 1), ('*', 2), ('/', 2)]);

    println!("Input math operation, accepts +,-,*,/");
    let mut user_string = String::new();

    io::stdin()
        .read_line(&mut user_string)
        .expect("Failed to read");

    println!("Your string is {user_string}");

    // create a function that parses the string into [12, 3, /, 4, *, 2, -, 1]
    let math_vec = tokenize(&user_string);
    println!("math vec is {:#?}", math_vec);

    // create a operator stack and o/p queue
    let mut operator_stack: Vec<Token> = Vec::new();
    let mut output_queue: Vec<Token> = Vec::new();

    for token in math_vec {
        if !token.is_op() {
            output_queue.push(token);
        } else {
            while let Some(top_op) = operator_stack.last() {
                if top_op.precedence() >= token.precedence() {
                    output_queue.push(operator_stack.pop().unwrap());
                } else {
                    break;
                }
            }
            operator_stack.push(token);
        }
    }

    while let Some(token) = operator_stack.pop() {
        output_queue.push(token);
    }
    println!("new vector - {:#?}", output_queue);
    let mut eval_stack: Vec<f64> = Vec::new();
    for val in output_queue {
        match val {
            Token::Number(n) => {
                eval_stack.push(n);
            }
            Token::Op(n) => {
                let right_operand = eval_stack.pop().unwrap_or(0.0);
                let left_operand = eval_stack.pop().unwrap_or(0.0);
                match n {
                    '/' => {
                        let eval_value = left_operand / right_operand;
                        eval_stack.push(eval_value);
                    }
                    '*' => {
                        let eval_value = left_operand * right_operand;
                        eval_stack.push(eval_value);
                    }
                    '+' => {
                        let eval_value = left_operand + right_operand;
                        eval_stack.push(eval_value);
                    }
                    '-' => {
                        let eval_value = left_operand - right_operand;
                        eval_stack.push(eval_value);
                    }
                    _ => todo!(),
                }
            }
        }
    }
    println!("eval_stack is {:#?}", eval_stack);
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            let mut num_str = String::new();
            while let Some(&next) = chars.peek() {
                if next.is_ascii_digit() {
                    num_str.push(chars.next().unwrap());
                } else {
                    break;
                }
            }
            tokens.push(Token::Number(num_str.parse().unwrap()));
        } else if "+-*/".contains(c) {
            tokens.push(Token::Op(chars.next().unwrap()));
        } else {
            // Ignore whitespace or handle errors
            chars.next();
        }
    }
    tokens
}
