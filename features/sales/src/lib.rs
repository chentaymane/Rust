#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}

impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }

    pub fn insert_item(&mut self, s: &Store, ele: String) {
        if let Some(product) = s.products.iter().find(|p| p.0 == ele) {
            self.items.push(product.clone());
        }
    }

    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices: Vec<f32> =
            self.items.iter().map(|p| p.1).collect();

        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let total: f32 = prices.iter().sum();

        let discount: f32 = prices
            .iter()
            .take(prices.len() / 3)
            .sum();

        let percentage = if total > 0.0 {
            (total - discount) / total
        } else {
            1.0
        };

        self.receipt = prices
            .iter()
            .map(|p| (p * percentage * 100.0).round() / 100.0)
            .collect();

        self.receipt.clone()
    }
}