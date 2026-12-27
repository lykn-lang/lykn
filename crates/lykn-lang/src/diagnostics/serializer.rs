use crate::ast::sexpr::SExpr;

pub fn serialize_sexpr(expr: &SExpr) -> String {
    match expr {
        SExpr::Atom { .. } => expr.as_atom().unwrap().to_string(),
        SExpr::Keyword { value, .. } => format!(":{value}"),
        SExpr::String { value, .. } => format!("\"{value}\""),
        SExpr::Number { value, .. } => {
            if *value == value.floor() && value.is_finite() {
                format!("{}", *value as i64)
            } else {
                format!("{value}")
            }
        }
        SExpr::Bool { value: true, .. } => "true".to_string(),
        SExpr::Bool { value: false, .. } => "false".to_string(),
        SExpr::Null { .. } => "null".to_string(),
        SExpr::List {
            origin: Some(_), ..
        } => expr.to_string(),
        SExpr::List { values, .. } => {
            let inner: Vec<String> = values.iter().map(serialize_sexpr).collect();
            format!("({})", inner.join(" "))
        }
        SExpr::Cons { car, cdr, .. } => {
            format!("({} . {})", serialize_sexpr(car), serialize_sexpr(cdr))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    #[test]
    fn serialize_atom() {
        let expr = SExpr::atom("foo".to_string(), s());
        assert_eq!(serialize_sexpr(&expr), "foo");
    }

    #[test]
    fn serialize_keyword() {
        let expr = SExpr::Keyword {
            value: "name".to_string(),
            span: s(),
            annotation_occurrence: None,
        };
        assert_eq!(serialize_sexpr(&expr), ":name");
    }

    #[test]
    fn serialize_list() {
        let expr = SExpr::List {
            origin: None,
            values: vec![
                SExpr::atom("+".to_string(), s()),
                SExpr::Number {
                    value: 1.0,
                    span: s(),
                },
                SExpr::Number {
                    value: 2.0,
                    span: s(),
                },
            ],
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "(+ 1 2)");
    }

    #[test]
    fn serialize_string() {
        let expr = SExpr::String {
            value: "hello world".to_string(),
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "\"hello world\"");
    }

    #[test]
    #[allow(clippy::approx_constant)] // 3.14 is a sample float, not π
    fn serialize_number_non_integer_float() {
        let expr = SExpr::Number {
            value: 3.14,
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "3.14");
    }

    #[test]
    fn serialize_bool_true() {
        let expr = SExpr::Bool {
            value: true,
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "true");
    }

    #[test]
    fn serialize_bool_false() {
        let expr = SExpr::Bool {
            value: false,
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "false");
    }

    #[test]
    fn serialize_null() {
        let expr = SExpr::Null { span: s() };
        assert_eq!(serialize_sexpr(&expr), "null");
    }

    #[test]
    fn serialize_cons() {
        let car = SExpr::atom("a".to_string(), s());
        let cdr = SExpr::atom("b".to_string(), s());
        let expr = SExpr::Cons {
            car: Box::new(car),
            cdr: Box::new(cdr),
            span: s(),
        };
        assert_eq!(serialize_sexpr(&expr), "(a . b)");
    }
}
