use std::sync::Mutex;

use chrono::{NaiveDate, NaiveDateTime};
use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::invoices::{Invoice, InvoiceIssuer, InvoiceLine, InvoiceRecipient, InvoiceSearchPage};
use crate::domain::port::invoices::InvoiceRepository;
use crate::infrastructure::postgres::error::{lock_client, map_query_error, map_transaction_error};

pub struct PostgresInvoiceRepository {
    client: Mutex<Client>,
}

impl PostgresInvoiceRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| format!("Connexion PostgreSQL factures impossible: {error}"))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl InvoiceRepository for PostgresInvoiceRepository {
    fn search(
        &self,
        number: Option<&str>,
        customer: Option<&str>,
        status: Option<&str>,
        start_date: Option<&str>,
        end_date: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> Result<InvoiceSearchPage, DomainError> {
        let mut client = lock_client(&self.client, "postgres invoices client lock")?;
        let number = number.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let customer = customer.map(|value| value.trim().to_lowercase()).filter(|value| !value.is_empty());
        let status = status.map(|value| value.trim().to_uppercase()).filter(|value| !value.is_empty());
        let start_date = parse_filter_date(start_date)?;
        let end_date = parse_filter_date(end_date)?;
        let page = page.max(1);
        let page_size = page_size.clamp(1, 100);
        let offset = i64::from((page - 1) * page_size);
        let page_size = i64::from(page_size);
        let total = client
            .query_one(
                "
                SELECT COUNT(*) AS total
                FROM cybermanager.cm_invoices
                WHERE ($1::text IS NULL OR LOWER(number) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR LOWER(customer_name) LIKE '%' || $2 || '%')
                  AND ($3::text IS NULL OR status = $3)
                  AND ($4::date IS NULL OR issued_at >= $4::date)
                  AND ($5::date IS NULL OR issued_at < ($5::date + INTERVAL '1 day'))
                ",
                &[&number, &customer, &status, &start_date, &end_date],
            )
            .map_err(|error| map_query_error("count invoices", error))?
            .get::<_, i64>("total") as u64;
        let rows = client
            .query(
                "
                SELECT id, number, customer_name, status, issued_at, issuer_legal_name,
                       issuer_registration_number, issuer_tax_identifier, issuer_address, issuer_phone, issuer_email,
                       recipient_name, recipient_email, recipient_address,
                       total_ht_cents, total_vat_cents, total_cents, pdf_status
                FROM cybermanager.cm_invoices
                WHERE ($1::text IS NULL OR LOWER(number) LIKE '%' || $1 || '%')
                  AND ($2::text IS NULL OR LOWER(customer_name) LIKE '%' || $2 || '%')
                  AND ($3::text IS NULL OR status = $3)
                  AND ($4::date IS NULL OR issued_at >= $4::date)
                  AND ($5::date IS NULL OR issued_at < ($5::date + INTERVAL '1 day'))
                ORDER BY issued_at DESC, id DESC
                LIMIT $6 OFFSET $7
                ",
                &[&number, &customer, &status, &start_date, &end_date, &page_size, &offset],
            )
            .map_err(|error| map_query_error("search invoices", error))?;

        let items = rows
            .into_iter()
            .map(|row| map_invoice_row(&mut client, row))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(InvoiceSearchPage { items, total })
    }

    fn find_by_id(&self, id: u64) -> Result<Option<Invoice>, DomainError> {
        let mut client = lock_client(&self.client, "postgres invoices client lock")?;
        let row = client
            .query_opt(
                "
                SELECT id, number, customer_name, status, issued_at, issuer_legal_name,
                       issuer_registration_number, issuer_tax_identifier, issuer_address, issuer_phone, issuer_email,
                       recipient_name, recipient_email, recipient_address,
                       total_ht_cents, total_vat_cents, total_cents, pdf_status
                FROM cybermanager.cm_invoices
                WHERE id = $1
                ",
                &[&(id as i64)],
            )
            .map_err(|error| map_query_error("find invoice by id", error))?;
        Ok(row.map(|row| map_invoice_row(&mut client, row)).transpose()?)
    }

    fn save(&mut self, invoice: Invoice) -> Result<Invoice, DomainError> {
        let mut client = lock_client(&self.client, "postgres invoices client lock")?;
        let issued_at = NaiveDateTime::parse_from_str(&invoice.issued_at, "%d/%m/%Y %H:%M")
            .or_else(|_| NaiveDateTime::parse_from_str(&invoice.issued_at, "%d/%m/%Y %H:%M:%S"))
            .unwrap_or_else(|_| chrono::Local::now().naive_local());
        let mut transaction = client
            .transaction()
            .map_err(|error| map_transaction_error("invoice transaction", error))?;
        transaction
            .execute(
                "
                INSERT INTO cybermanager.cm_invoices
                    (id, number, customer_name, status, issued_at,
                     issuer_legal_name, issuer_registration_number, issuer_tax_identifier, issuer_address, issuer_phone, issuer_email,
                     recipient_name, recipient_email, recipient_address,
                     total_ht_cents, total_vat_cents, total_cents, pdf_status)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
                ON CONFLICT (id) DO UPDATE
                SET number = EXCLUDED.number,
                    customer_name = EXCLUDED.customer_name,
                    status = EXCLUDED.status,
                    issued_at = EXCLUDED.issued_at,
                    issuer_legal_name = EXCLUDED.issuer_legal_name,
                    issuer_registration_number = EXCLUDED.issuer_registration_number,
                    issuer_tax_identifier = EXCLUDED.issuer_tax_identifier,
                    issuer_address = EXCLUDED.issuer_address,
                    issuer_phone = EXCLUDED.issuer_phone,
                    issuer_email = EXCLUDED.issuer_email,
                    recipient_name = EXCLUDED.recipient_name,
                    recipient_email = EXCLUDED.recipient_email,
                    recipient_address = EXCLUDED.recipient_address,
                    total_ht_cents = EXCLUDED.total_ht_cents,
                    total_vat_cents = EXCLUDED.total_vat_cents,
                    total_cents = EXCLUDED.total_cents,
                    pdf_status = EXCLUDED.pdf_status
                ",
                &[
                    &(invoice.id as i64),
                    &invoice.number,
                    &invoice.customer_name,
                    &invoice.status,
                    &issued_at,
                    &invoice.issuer.legal_name,
                    &invoice.issuer.registration_number,
                    &invoice.issuer.tax_identifier,
                    &invoice.issuer.address,
                    &invoice.issuer.phone,
                    &invoice.issuer.email,
                    &invoice.recipient.name,
                    &invoice.recipient.email,
                    &invoice.recipient.address,
                    &(invoice.total_ht_cents as i64),
                    &(invoice.total_vat_cents as i64),
                    &(invoice.total_cents as i64),
                    &invoice.pdf_status,
                ],
            )
            .map_err(|error| map_query_error("upsert invoice", error))?;
        transaction
            .execute(
                "DELETE FROM cybermanager.cm_invoice_lines WHERE invoice_id = $1",
                &[&(invoice.id as i64)],
            )
            .map_err(|error| map_query_error("delete invoice lines", error))?;
        for line in &invoice.lines {
            transaction
                .execute(
                    "
                    INSERT INTO cybermanager.cm_invoice_lines
                        (invoice_id, label, quantity, unit_price_cents, unit_price_ht_cents, vat_rate_percent, vat_cents)
                    VALUES ($1, $2, $3, $4, $5, $6, $7)
                    ",
                    &[
                        &(invoice.id as i64),
                        &line.label,
                        &(line.quantity as i32),
                        &(line.unit_price_ht_cents as i64),
                        &(line.unit_price_ht_cents as i64),
                        &line.vat_rate_percent,
                        &(line.vat_cents as i64),
                    ],
                )
                .map_err(|error| map_query_error("insert invoice line", error))?;
        }
        transaction
            .commit()
            .map_err(|error| map_transaction_error("commit invoice", error))?;
        Ok(invoice)
    }

    fn delete(&mut self, id: u64) -> Result<(), DomainError> {
        let mut client = lock_client(&self.client, "postgres invoices client lock")?;
        client
            .execute(
                "DELETE FROM cybermanager.cm_invoices WHERE id = $1",
                &[&(id as i64)],
            )
            .map_err(|error| map_query_error("delete invoice", error))?;
        Ok(())
    }

    fn next_id(&mut self) -> Result<u64, DomainError> {
        let mut client = lock_client(&self.client, "postgres invoices client lock")?;
        let row = client
            .query_one("SELECT COALESCE(MAX(id), 0) + 1 AS next_id FROM cybermanager.cm_invoices", &[])
            .map_err(|error| map_query_error("next invoice id", error))?;
        Ok(row.get::<_, i64>("next_id") as u64)
    }
}

fn map_invoice_row(client: &mut Client, row: postgres::Row) -> Result<Invoice, DomainError> {
    let invoice_id = row.get::<_, i64>("id") as u64;
    let lines = client
        .query(
            "
            SELECT label, quantity, unit_price_ht_cents, vat_rate_percent, vat_cents
            FROM cybermanager.cm_invoice_lines
            WHERE invoice_id = $1
            ORDER BY id ASC
            ",
            &[&(invoice_id as i64)],
        )
        .map_err(|error| map_query_error("invoice lines query", error))?
        .into_iter()
        .map(|entry| InvoiceLine {
            label: entry.get("label"),
            quantity: entry.get::<_, i32>("quantity") as u32,
            unit_price_ht_cents: entry.get::<_, i64>("unit_price_ht_cents") as u64,
            vat_rate_percent: entry.get::<_, f64>("vat_rate_percent"),
            vat_cents: entry.get::<_, i64>("vat_cents") as u64,
        })
        .collect();

    Ok(Invoice {
        id: invoice_id,
        number: row.get("number"),
        customer_name: row.get("customer_name"),
        status: row.get("status"),
        issued_at: row.get::<_, NaiveDateTime>("issued_at").format("%d/%m/%Y %H:%M").to_string(),
        issuer: InvoiceIssuer {
            legal_name: row.get("issuer_legal_name"),
            registration_number: row.get("issuer_registration_number"),
            tax_identifier: row.get("issuer_tax_identifier"),
            address: row.get("issuer_address"),
            phone: row.get("issuer_phone"),
            email: row.get("issuer_email"),
        },
        recipient: InvoiceRecipient {
            name: row.get("recipient_name"),
            email: row.get("recipient_email"),
            address: row.get("recipient_address"),
        },
        total_ht_cents: row.get::<_, i64>("total_ht_cents") as u64,
        total_vat_cents: row.get::<_, i64>("total_vat_cents") as u64,
        total_cents: row.get::<_, i64>("total_cents") as u64,
        lines,
        pdf_status: row.get("pdf_status"),
    })
}

fn parse_filter_date(value: Option<&str>) -> Result<Option<NaiveDate>, DomainError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(Some)
        .map_err(|error| {
            DomainError::validation(format!("Date de filtre facture invalide `{value}`: {error}"))
        })
}
