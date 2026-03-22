use grepr::{Config, search, search_no_case_sensitive};
use std::fs;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn load_config() {
        let args: Vec<String> = vec![
            String::from("program"),
            String::from("text_to_find"),
            String::from("poem.txt"),
        ];

        match Config::build(&args) {
            Ok(c) => println!("Config builded {}, {}", c.re, c.path),
            Err(e) => panic!("Error: {e}"),
        }
    }

    #[test]
    #[should_panic]
    fn not_enough_arguments() {
        let args: Vec<String> = vec![String::from("program"), String::from("text_to_find")];

        match Config::build(&args) {
            Ok(c) => println!("Config builded {}, {}", c.re, c.path),
            Err(e) => panic!("Error: {e}"),
        }
    }

    #[test]
    #[should_panic]
    fn file_not_found() {
        let args: Vec<String> = vec![
            String::from("program"),
            String::from("text_to_find"),
            String::from("file.txt"),
        ];

        let config = Config::build(&args).unwrap();

        match fs::read_to_string(config.path) {
            Ok(_) => println!("File readed"),
            Err(e) => panic!("Error {e}"),
        }
    }

    #[test]
    fn read_file() {
        let args: Vec<String> = vec![
            String::from("program"),
            String::from("text_to_find"),
            String::from("poem.txt"),
        ];

        let config = Config::build(&args).unwrap();

        match fs::read_to_string(config.path) {
            Ok(_) => println!("File readed"),
            Err(e) => panic!("Error {e}"),
        }
    }

    #[test]
    fn search_pattern_found() {
        let content = "\
            Rust is a very hard language to learn
            But is very fast
            ";
        assert!(search("Rust", content).len() > 0)
    }

    #[test]
    fn search_pattern_not_found() {
        let content = "\
            Rust is a very hard language to learn
            But is very fast
            ";
        assert!(search("Go", content).len() == 0)
    }

    #[test]
    fn search_not_case_sensitive() {
        let content = "\
            Amo mucho a honguito porque esta Pompufido
            Y mi amorsito siempre destruye a honguito
            ";
        assert!(search_no_case_sensitive("HoNgUiTo", content).len() > 0)
    }
}
