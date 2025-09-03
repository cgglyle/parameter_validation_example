fn main() {
    println!("Hello, world!");
}

fn enter_info(
    name: String,
    age: String,
    gender: String,
    email: String,
) -> Person {
    Person {
        name,
        age,
        gender,
        email,
    }
}

struct Person {
    name: String,
    age: String,
    gender: String,
    email: String,
}

#[cfg(test)]
mod tests {
    use crate::enter_info;

    #[test]
    fn it_works() {
        let person = enter_info(
            "John Doe".to_string(),
            "21".to_string(),
            "male".to_string(),
            "john_doe@heylyle.com".to_string()
        );

        assert_eq!(person.name, "John Doe");
        assert_eq!(person.age, "21");
        assert_eq!(person.gender, "male");
        assert_eq!(person.email, "john_doe@heylyle.com");
    }

    #[test]
    fn error_1() {
        let person = enter_info(
            "John Doe".to_string(),
            "male".to_string(),
            "21".to_string(),
            "john_doe@heylyle.com".to_string()
        );

        assert_eq!(person.name, "John Doe");
        assert_eq!(person.age, "21");
        assert_eq!(person.gender, "male");
        assert_eq!(person.email, "john_doe@heylyle.com");
    }
}