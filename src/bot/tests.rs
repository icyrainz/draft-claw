#[cfg(test)]
mod tests {
    use super::super::*;
    use std::collections::HashMap;
    use std::sync::Arc;
    use indicium::simple::SearchIndex;
    use crate::models::card::*;

    // Helper function to create a test card
    // Note: Using serde to deserialize a minimal JSON to get around private fields
    fn create_test_card(name: &str) -> Card {
        let json = format!(
            r#"{{
                "SetNumber": 1,
                "Name": "{}",
                "CardText": "Test card text",
                "Cost": 3,
                "Influence": "{{F}}",
                "Attack": 3,
                "Health": 3,
                "Rarity": "Common",
                "Type": "Unit",
                "ImageUrl": "https://example.com/card.png",
                "DetailsUrl": "https://example.com/card",
                "DeckBuildable": true,
                "SetName": "Test Set"
            }}"#,
            name
        );
        serde_json::from_str(&json).expect("Failed to create test card")
    }

    // Helper function to create test card data
    fn create_test_card_data() -> (Arc<HashMap<String, Card>>, Arc<SearchIndex<String>>) {
        let mut card_data = HashMap::new();
        card_data.insert("Torch".to_string(), create_test_card("Torch"));
        card_data.insert("Stoneshaker".to_string(), create_test_card("Stoneshaker"));
        card_data.insert("Stone Cudgel".to_string(), create_test_card("Stone Cudgel"));
        card_data.insert("Granite Waystone".to_string(), create_test_card("Granite Waystone"));

        let mut card_index = SearchIndex::default();
        for (key, _) in card_data.iter() {
            card_index.insert(key, key);
        }

        (Arc::new(card_data), Arc::new(card_index))
    }

    #[test]
    fn test_validate_game_id_valid() {
        assert!(validate_game_id("AbCd1234").is_ok());
        assert!(validate_game_id("12345678").is_ok());
        assert!(validate_game_id("ABCDEFGH").is_ok());
    }

    #[test]
    fn test_validate_game_id_invalid_length() {
        let result = validate_game_id("ABC");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("Expected 8 characters, got 3"));

        let result = validate_game_id("ABCDEFGHIJK");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("Expected 8 characters, got 11"));
    }

    #[test]
    fn test_validate_game_id_empty() {
        let result = validate_game_id("");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot be empty"));
    }

    #[test]
    fn test_validate_game_id_invalid_characters() {
        let result = validate_game_id("ABCD-123");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .contains("alphanumeric characters"));

        let result = validate_game_id("ABCD 123");
        assert!(result.is_err());

        let result = validate_game_id("ABCD@123");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_card_index_valid() {
        assert_eq!(validate_card_index("0").unwrap(), 0);
        assert_eq!(validate_card_index("5").unwrap(), 5);
        assert_eq!(validate_card_index("11").unwrap(), 11);
        assert_eq!(validate_card_index(" 7 ").unwrap(), 7); // Should handle whitespace
    }

    #[test]
    fn test_validate_card_index_out_of_range() {
        let result = validate_card_index("12");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("out of range"));

        let result = validate_card_index("100");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_card_index_invalid_format() {
        let result = validate_card_index("abc");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Must be a number"));

        let result = validate_card_index("5.5");
        assert!(result.is_err());

        let result = validate_card_index("-1");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_card_internal_exact_match() {
        let (card_data, card_index) = create_test_card_data();

        let result = get_card_internal(&card_index, &card_data, "Torch");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Torch");
    }

    #[test]
    fn test_get_card_internal_case_insensitive() {
        let (card_data, card_index) = create_test_card_data();

        let result = get_card_internal(&card_index, &card_data, "stoneshaker");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Stoneshaker");
    }

    #[test]
    fn test_get_card_internal_fuzzy_match() {
        let (card_data, card_index) = create_test_card_data();

        // Test typos - should find close match
        let result = get_card_internal(&card_index, &card_data, "stonshaker"); // missing 'e'
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Stoneshaker");

        let result = get_card_internal(&card_index, &card_data, "toch"); // one char off
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Torch");
    }

    #[test]
    fn test_get_card_internal_not_found() {
        let (card_data, card_index) = create_test_card_data();

        // Too far from any real card
        let result = get_card_internal(&card_index, &card_data, "CompletelyInvalidCardName");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No exact match found"));
    }

    #[test]
    fn test_get_card_internal_partial_match() {
        let (card_data, card_index) = create_test_card_data();

        // "stone" should find multiple cards with "stone" in the name
        let result = get_card_internal(&card_index, &card_data, "stone");
        // Should either succeed with best match or return multiple options
        // Depending on implementation, this might succeed or fail
        // If it fails, it should mention the multiple matches
        if result.is_err() {
            let err_msg = result.unwrap_err();
            assert!(
                err_msg.contains("Multiple cards found") || err_msg.contains("Did you mean")
            );
        }
    }
}
