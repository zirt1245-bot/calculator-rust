use std::io;
use evalexpr::*;
fn main() {
    println!("---Калькулятор---");
    cal();
}

fn cal () {
    loop {
        println!("\nВведи что хочешь подсчитать: \n");
        let error = "Что-то пошло не так";
        let mut user_data: String = String::new();
        io::stdin().read_line(&mut user_data).expect(error);
        if user_data.trim() == "exit" {
            println!("\nПока!");
            break;
        }
        let result = eval(  &user_data.trim());
        match result {
            Ok(val) => println!("Результат: {}", val),
            Err(e) => println!("Ошибка: {}", e),
        }
        println!("\nДля выхода напиши 'exit'");
    }
}