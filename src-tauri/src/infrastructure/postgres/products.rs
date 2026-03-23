use std::sync::Mutex;

use postgres::{Client, NoTls, Row};

use crate::domain::error::DomainError;
use crate::domain::model::products::{
    Product, ProductId, ProductStatus, ProductType, ProductTypeId,
};
use crate::domain::port::products::ProductRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error};

pub struct PostgresProductRepository {
    client: Mutex<Client>,
}

impl PostgresProductRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL produits impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl ProductRepository for PostgresProductRepository {
    fn next_id(&mut self) -> Result<ProductId, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_products", &[])
            .map_err(|error| map_query_error("next product id query", error))?;
        Ok(ProductId(row.get::<_, i64>("next_id") as u64))
    }

    fn next_product_type_id(&mut self) -> Result<ProductTypeId, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let row = client
            .query_one(
                "SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_product_types",
                &[],
            )
            .map_err(|error| map_query_error("next product type id query", error))?;
        Ok(ProductTypeId(row.get::<_, i64>("next_id") as u64))
    }

    fn save(&mut self, product: Product) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_products (id, category, name, product_type_id, price_cents, status)
                VALUES ($1, $2, $3, $4, $5, $6)
                ON CONFLICT (id) DO UPDATE
                SET category = EXCLUDED.category,
                    name = EXCLUDED.name,
                    product_type_id = EXCLUDED.product_type_id,
                    price_cents = EXCLUDED.price_cents,
                    status = EXCLUDED.status
                ",
                &[
                    &(product.id().0 as i64),
                    &product.category(),
                    &product.name(),
                    &(product.product_type_id().0 as i64),
                    &(product.price_cents() as i64),
                    &product.status().as_str(),
                ],
            )
            .map_err(|error| map_query_error("save product query", error))?;
        Ok(())
    }

    fn save_product_type(&mut self, product_type: ProductType) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_product_types (id, name, vat_rate_percent)
                VALUES ($1, $2, $3)
                ON CONFLICT (id) DO UPDATE
                SET name = EXCLUDED.name,
                    vat_rate_percent = EXCLUDED.vat_rate_percent
                ",
                &[
                    &(product_type.id().0 as i64),
                    &product_type.name(),
                    &product_type.vat_rate_percent(),
                ],
            )
            .map_err(|error| map_query_error("save product type query", error))?;
        Ok(())
    }

    fn find_by_id(&self, id: ProductId) -> Result<Option<Product>, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, category, name, product_type_id, price_cents, status
                FROM cybermanager.cm_products
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find product by id query", error))?;
        row.map(map_product_row).transpose()
    }

    fn find_product_type_by_id(&self, id: ProductTypeId) -> Result<Option<ProductType>, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, name, vat_rate_percent
                FROM cybermanager.cm_product_types
                WHERE id = $1
                ",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("find product type by id query", error))?;
        row.map(map_product_type_row).transpose()
    }

    fn search(
        &self,
        term: Option<&str>,
        status: Option<ProductStatus>,
        category: Option<&str>,
    ) -> Result<Vec<Product>, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let term = term.map(|value| value.trim().to_lowercase());
        let category = category.map(|value| value.trim().to_lowercase());
        let status = status.map(|value| value.as_str().to_string());

        let rows = client
            .query(
                "
                SELECT id, category, name, product_type_id, price_cents, status
                FROM cybermanager.cm_products
                WHERE ($1::text IS NULL OR LOWER(name) LIKE '%' || $1 || '%' OR LOWER(category) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR status = $2)
                  AND ($3::text IS NULL OR LOWER(category) = $3)
                ORDER BY name ASC
                ",
                &[&term, &status, &category],
            )
            .map_err(|error| map_query_error("search products query", error))?;
        rows.into_iter().map(map_product_row).collect()
    }

    fn search_product_types(&self, term: Option<&str>) -> Result<Vec<ProductType>, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let term = term.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let rows = client
            .query(
                "
                SELECT id, name, vat_rate_percent
                FROM cybermanager.cm_product_types
                WHERE ($1::text IS NULL OR LOWER(name) LIKE '%' || $1 || '%')
                ORDER BY name ASC
                ",
                &[&term],
            )
            .map_err(|error| map_query_error("search product types query", error))?;
        rows.into_iter().map(map_product_type_row).collect()
    }

    fn delete(&mut self, id: ProductId) -> Result<bool, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let deleted = client
            .execute(
                "DELETE FROM cybermanager.cm_products WHERE id = $1",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("delete product query", error))?;
        Ok(deleted > 0)
    }

    fn delete_product_type(&mut self, id: ProductTypeId) -> Result<bool, DomainError> {
        let mut client = lock_client(&self.client, "postgres products client lock")?;
        let deleted = client
            .execute(
                "DELETE FROM cybermanager.cm_product_types WHERE id = $1",
                &[&(id.0 as i64)],
            )
            .map_err(|error| map_query_error("delete product type query", error))?;
        Ok(deleted > 0)
    }
}

fn map_product_row(row: Row) -> Result<Product, DomainError> {
    let id = row.get::<_, i64>("id") as u64;
    let name = row.get::<_, String>("name");
    let category = row.get::<_, String>("category");
    let product_type_id = row.get::<_, i64>("product_type_id") as u64;
    let price_cents = row.get::<_, i64>("price_cents") as u64;
    let status = ProductStatus::parse(&row.get::<_, String>("status"))
        .map_err(|error| DomainError::validation(error.to_string()))?;

    let mut product = Product::create(
        ProductId(id),
        name,
        category,
        ProductTypeId(product_type_id),
        price_cents,
    )
        .map_err(|error| DomainError::validation(error.to_string()))?;
    if status == ProductStatus::Disabled {
        product.disable();
    }
    Ok(product)
}

fn map_product_type_row(row: Row) -> Result<ProductType, DomainError> {
        ProductType::create(
        ProductTypeId(row.get::<_, i64>("id") as u64),
        row.get::<_, String>("name"),
        row.get::<_, f64>("vat_rate_percent"),
    )
    .map_err(DomainError::validation)
}

#[cfg(test)]
mod tests {
    use super::PostgresProductRepository;
    use crate::infrastructure::configuration::AppConfig;
    use crate::domain::model::products::{Product, ProductStatus, ProductType};
    use crate::domain::port::products::ProductRepository;
    use crate::infrastructure::postgres::migrations::run_startup_migrations;

    #[test]
    fn persists_product_roundtrip_in_postgres() {
        let database_url = AppConfig::from_environment()
            .database_url
            .expect("database url");
        run_startup_migrations(&database_url).expect("run migrations");
        let mut repository = PostgresProductRepository::new(&database_url).expect("postgres repo");
        let product_type = ProductType::create(
            repository.next_product_type_id().expect("next product type id"),
            "Type test pg",
            20,
        )
        .expect("product type");
        repository
            .save_product_type(product_type.clone())
            .expect("save product type");
        let product = Product::create(
            repository.next_id().expect("next product id"),
            "Test produit pg",
            "Tests",
            product_type.id(),
            777,
        )
            .expect("product");
        let id = product.id();

        repository.save(product).expect("save product");
        let loaded = repository.find_by_id(id).expect("query product").expect("stored product");

        assert_eq!(loaded.name(), "Test produit pg");
        assert_eq!(loaded.price_cents(), 777);
        assert_eq!(loaded.status(), ProductStatus::Active);
        assert_eq!(loaded.product_type_id(), product_type.id());

        assert!(repository.delete(id).expect("delete product"));
        assert!(repository
            .delete_product_type(product_type.id())
            .expect("delete product type"));
    }
}
