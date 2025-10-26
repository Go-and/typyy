// Мы напишем код на Rust с объяснением некоторых основных типов и конструкций.
// Рассмотрим: примитивные типы, кортежи, массивы, структуры, перечисления, а также ссылки и заимствования.
// Также затронем некоторые аспекты системы владения.

// Вот пример кода на Rust с подробными объяснениями основных типов и особенностей системы типов:


// === 1. Скалярные типы (Scalar Types) ===

// Целочисленные типы (целые числа со знаком и без)
//let integer_i32: i32 = -42;        // 32-битное целое со знаком
//let integer_u8: u8 = 255;          // 8-битное целое без знака (0-255)
//let integer_hex: i16 = 0x1A;       // Шестнадцатеричный литерал
//let integer_bin: u8 = 0b1111_0000; // Двоичный литерал с разделителем

// Числа с плавающей точкой
//let float_f64: f64 = 3.14;         // 64-битное число с плавающей точкой
//let float_f32: f32 = 2.5f32;       // 32-битное число (суффикс типа)

// Логический тип
//let boolean: bool = true;          // Может быть true или false

// Символьный тип
//let character: char = '🦀';        // Unicode-символ (4 байта)

// === 2. Составные типы (Compound Types) ===

// Кортеж (Tuple) - фиксированная длина, гетерогенные типы
//let tuple: (i32, f64, char) = (42, 6.28, 'z');
//let (x, y, z) = tuple;             // Деструктуризация кортежа
//let first = tuple.0;               // Доступ по индексу

// Массив (Array) - фиксированная длина, гомогенные типы
//let array: [i32; 3] = [1, 2, 3];   // Тип [Т; N]
//let first_element = array[0];       // Доступ по индексу
//let zeros = [0u8; 10];             // Массив из 10 нулей

// === 3. Строки ===

// Строковый срез (&str) - неизменяемая ссылка на UTF-8 данные
//let string_slice: &str = "Hello, Rust!";
//let substring = &string_slice[0..5]; // Срез "Hello"

// Тип String - изменяемая строка в куче
//let mut string: String = String::from("Hello");
//string.push_str(" World!");        // Изменение строки

// === 4. Пользовательские типы ===

// Структура
struct Person {
    name: String,
    age: u8,
}

impl Person {
    // Метод структуры
    fn introduce(&self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }
}

let person = Person {
    name: String::from("Alice"),
    age: 30,
};

// Перечисление
enum WebEvent {
    PageLoad,                       // Вариант без данных
    KeyPress(char),                 // С одним значением
    Paste(String),                  // С данными String
    Click { x: i64, y: i64 },      // С анонимной структурой
}

// === 5. Обобщенные типы (Generics) ===

struct Point<T> {
    x: T,
    y: T,
}

//let integer_point = Point { x: 5, y: 10 };
//let float_point = Point { x: 1.0, y: 4.0 };

// === 6. Ссылки и заимствование ===

//let original = 10;
//let reference = &original;         // Неизменяемая ссылка
//let ref_count: &i32 = &5;          // Явное указание типа ссылки

//let mut value = 15;
//let mutable_ref = &mut value;      // Изменяемая ссылка (только одна!)
//*mutable_ref += 1;                 // Разыменование для изменения

// === 7. Типы-упаковки (Smart Pointers) ===

use std::rc::Rc;
use std::cell::RefCell;

//let shared = Rc::new(5);           // Счётчик ссылок
//let ref_cell = RefCell::new(42);   // Внутренняя изменяемость

// === 8. Типы Option и Result ===

// Option<T> - может содержать Some(T) или None
//let some_number: Option<i32> = Some(5);
//let absent_number: Option<i32> = None;

// Result<T, E> - для обработки ошибок
//let success: Result<i32, &str> = Ok(42);
//let failure: Result<i32, &str> = Err("Error message");

// === 9. Приведение типов ===

//let decimal = 3.1415;
//let integer = decimal as u8;       // Явное приведение (3)

// === 10. Вывод типов ===

//let inferred = 42;                 // Компилятор выведет i32
//let parsed = "3".parse::<u32>().unwrap(); // Турбо-рыба ::<>

fn main() {
    // Демонстрация работы с типами
    println!("Строка: {}", string);
    println!("Кортеж: {:?}", tuple);
    println!("Массив: {:?}", array);
    println!("Структура: {}", person.introduce());
    
    // Сопоставление с Option
    if let Some(num) = some_number {
        println!("Получили число: {}", num);
    }
    
    // Обработка Result
    match success {
        Ok(value) => println!("Успех: {}", value),
        Err(e) => println!("Ошибка: {}", e),
    }
}
// Ключевые особенности системы типов Rust:
// Статическая типизация - все типы известны на этапе компиляции

// Вывод типов - компилятор часто может определить типы автоматически

// Владение и заимствование:

// Каждое значение имеет владельца

// Может быть только одна изменяемая ссылка или несколько неизменяемых

// Ссылки всегда должны быть валидными

// Основные категории типов:

// Скалярные: целые, вещественные, логические, символы

// Составные: кортежи, массивы

// Ссылочные: &T, &mut T

// Умные указатели: Box<T>, Rc<T>, RefCell<T>

// Особые типы для безопасности:

// Option<T> - для опциональных значений

// Result<T, E> - для обработки ошибок

// Типажи (traits) - система полиморфизма Rust:

// rust
// trait Display {
//     fn fmt(&self) -> String;
// }

// impl Display for Person {
//     fn fmt(&self) -> String {
//         format!("Person({}, {})", self.name, self.age)
//     }
// }
// Этот код демонстрирует основные типы данных Rust и принципы работы с ними. Система типов Rust помогает предотвращать множество ошибок на этапе компиляции, обеспечивая безопасность памяти без потери производительности.

