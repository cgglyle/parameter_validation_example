fn main() {
    println!("Hello, world!");
}

fn enter_info(
    name: Name,
    age: Age,
    gender: Gender,
    email: Email,
) -> Person {
    Person {
        name: name.value,
        age: age.0.to_string(),
        gender: gender.value(),
        email: email.0,
    }
}
struct Name{
    value: String,
}
impl Name {
    fn new(value: String) -> Result<Self, String> {
        if value.len() >= 32 {
           return Err("Name too long".to_string());
        }
        Ok(Name{value})
    }
}
struct Age(u32);
enum Gender {
    Male, Female
}

impl Gender {
    fn value(&self) -> String {
       match self {
           Gender::Male => {"male".to_string()}
           Gender::Female => {"female".to_string()}
       }
    }
}
struct Email(String);

struct Person {
    name: String,
    age: String,
    gender: String,
    email: String,
}

#[cfg(test)]
mod tests {
    use crate::{enter_info, Age, Email, Gender, Name};

    #[test]
    fn it_works() {
        let person = enter_info(
            Name::new("John Doe".to_string()).unwrap(),
            Age(21),
            Gender::Male,
            Email("john_doe@heylyle.com".to_string())
        );

        assert_eq!(person.name, "John Doe");
        assert_eq!(person.age, "21");
        assert_eq!(person.gender, "male");
        assert_eq!(person.email, "john_doe@heylyle.com");
    }

    #[test]
    fn test() {
        let result = Name::new("John Doe".repeat(32).to_string());
        assert!(result.is_err());
    }
}