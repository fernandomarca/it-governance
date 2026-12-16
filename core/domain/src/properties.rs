//! Property-based tests: rules that must hold for any input, not only for hand-picked examples.

use proptest::prelude::*;

use crate::identity::Email;

proptest! {
    #[test]
    fn an_accepted_email_is_normalized_and_stable(local in "[a-zA-Z0-9._%+-]{1,20}", domain in "[a-zA-Z0-9-]{1,20}\\.[a-zA-Z]{2,6}") {
        let email = Email::parse(&format!("  {local}@{domain} ")).unwrap();

        prop_assert_eq!(email.as_str(), email.as_str().to_lowercase());
        prop_assert_eq!(Email::parse(email.as_str()).unwrap(), email.clone(), "parsing is idempotent");
    }

    #[test]
    fn any_text_without_an_at_sign_is_rejected(text in "[^@]*") {
        prop_assert!(Email::parse(&text).is_err());
    }

}
