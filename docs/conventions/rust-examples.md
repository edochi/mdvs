# Rust conventions: bad and good

Pairs of code for the rules in [`rust.md`](rust.md), on a toy orders service. A
reviewer with the conventions lens goes through them one by one: for each pair,
is the bad form anywhere in the code under review?

Add a pair when a review finds a new mistake of this kind: the rule it breaks,
the bad form, the good form, and one line on why.

## 1. A function on one type's data is a method

Rule: _Behaviour lives with its data._

```rust
// Bad
pub fn order_total(order: &Order) -> Cents {
    order.lines.iter().map(|line| line.price * line.quantity).sum()
}

// Good
impl Order {
    /// The sum of every line's price times its quantity.
    pub fn total(&self) -> Cents {
        self.lines.iter().map(|line| line.price * line.quantity).sum()
    }
}
```

## 2. A loader belongs to its type

Rule: _A constructor belongs to its type._

```rust
// Bad
pub fn load_price_list(path: &Path) -> Result<PriceList, CatalogueError> { ... }

// Good
impl PriceList {
    /// Read and validate a price list from a JSON file.
    pub fn load(path: &Path) -> Result<Self, CatalogueError> { ... }
}
```

## 3. A long argument list fed from one struct

Rule: _Many arguments mean a missing type_ (clippy `too_many_arguments`).

```rust
// Bad
render_invoice(&plan.customer_name, &plan.street, &plan.city, plan.order_id, plan.total, ...);

// Good
plan.render();
```

## 4. The same pattern pasted in several places

Rule: _One definition, then reuse._

```rust
// Bad: in five parsers.
let re = Regex::new(r"^[A-Z]{3}-\d{4}$")?;

// Good: one type that can only hold a valid SKU.
pub struct Sku(String);

impl FromStr for Sku {
    type Err = SkuError;
    fn from_str(text: &str) -> Result<Self, Self::Err> { ... }
}
```

## 5. A fact defined in two languages

Rule: _One source for a fact shared across languages._

```rust
// Bad: Rust writes `order-<id>.done` with a line format, and a shell script parses both again.
// Good: Rust owns the format and prints what the script needs (`orders done --json`).
```
