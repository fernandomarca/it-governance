//! Testes de propriedade: regras que valem para qualquer entrada, não só para exemplos escolhidos.

use proptest::prelude::*;
use uuid::Uuid;

use crate::change_management::{GmudId, GmudNumber};

proptest! {
    #[test]
    fn every_assigned_number_is_valid_and_ends_with_the_id(id in any::<u128>(), year in 2000i16..=9999) {
        let id = GmudId::new(Uuid::from_u128(id));

        let number = GmudNumber::assign(id, year);

        prop_assert_eq!(GmudNumber::parse(number.as_str()), Ok(number.clone()), "o número gerado é aceito");
        let prefix = format!("GMUD-{}-", year);
        prop_assert!(number.as_str().starts_with(&prefix));
        let hex = id.value().simple().to_string();
        prop_assert!(number.as_str().ends_with(&hex[20..]));
    }

    #[test]
    fn any_text_outside_the_format_is_rejected(text in "[^G].*") {
        prop_assert!(GmudNumber::parse(&text).is_err());
    }
}
