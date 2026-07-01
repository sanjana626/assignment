/// Inventory Management
///
/// Demonstrates the difference between ownership
/// and borrowing in Rust.

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    pub quantity: u32,
}

/// Borrow the inventory and calculate the total quantity.
/// This function does NOT take ownership.
pub fn total_quantity(inventory: &[Item]) -> u32 {
    let mut total = 0;

    for item in inventory {
        total += item.quantity;
    }

    total
}

/// Take ownership of the inventory and add a new item.
/// Returns the updated inventory.
pub fn add_item(mut inventory: Vec<Item>, item: Item) -> Vec<Item> {
    inventory.push(item);
    inventory
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total_quantity() {
        let inventory = vec![
            Item {
                name: String::from("Apple"),
                quantity: 10,
            },
            Item {
                name: String::from("Banana"),
                quantity: 5,
            },
            Item {
                name: String::from("Orange"),
                quantity: 8,
            },
        ];

        assert_eq!(total_quantity(&inventory), 23);
    }

    #[test]
    fn test_add_item() {
        let inventory = vec![
            Item {
                name: String::from("Book"),
                quantity: 2,
            },
        ];

        let updated = add_item(
            inventory,
            Item {
                name: String::from("Pen"),
                quantity: 10,
            },
        );

        assert_eq!(updated.len(), 2);
        assert_eq!(updated[1].name, "Pen");
        assert_eq!(updated[1].quantity, 10);
    }

    #[test]
    fn test_empty_inventory() {
        let inventory: Vec<Item> = Vec::new();

        assert_eq!(total_quantity(&inventory), 0);
    }

    #[test]
    fn test_add_to_empty_inventory() {
        let inventory: Vec<Item> = Vec::new();

        let updated = add_item(
            inventory,
            Item {
                name: String::from("Laptop"),
                quantity: 1,
            },
        );

        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].name, "Laptop");
    }
}