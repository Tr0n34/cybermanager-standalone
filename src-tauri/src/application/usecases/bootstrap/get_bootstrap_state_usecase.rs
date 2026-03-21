use crate::application::views::bootstrap::{
    BootstrapStateView, BoundedContextSummaryView, FeatureSummaryView, WorkspaceAreaView,
    WorkspaceMetricView,
};

pub struct GetBootstrapStateUseCase;

#[derive(Clone, Copy)]
struct FeatureCatalogEntry {
    code: &'static str,
    title: &'static str,
    bounded_context: &'static str,
    status: &'static str,
}

#[derive(Clone, Copy)]
struct BoundedContextDescriptor {
    name: &'static str,
    focus: &'static str,
}

impl GetBootstrapStateUseCase {
    pub fn execute(database_configured: bool) -> BootstrapStateView {
        let bounded_contexts = bounded_context_catalog()
            .into_iter()
            .map(|context| BoundedContextSummaryView {
                name: context.name,
                focus: context.focus,
            })
            .collect();

        let features = feature_catalog()
            .into_iter()
            .map(|feature| FeatureSummaryView {
                code: feature.code,
                title: feature.title,
                bounded_context: feature.bounded_context,
                area_key: area_key_for_feature(feature.code, feature.bounded_context),
                status: feature.status,
                document_path: document_path_for_feature(feature.code, feature.title),
            })
            .collect();

        BootstrapStateView {
            application_name: "CyberManager",
            shell_version: env!("CARGO_PKG_VERSION"),
            tauri_available: true,
            database_configured,
            bounded_contexts,
            workspace_areas: workspace_area_catalog(),
            features,
        }
    }
}

fn bounded_context_catalog() -> Vec<BoundedContextDescriptor> {
    vec![
        BoundedContextDescriptor {
            name: "auth",
            focus: "Authentification et utilisateur courant",
        },
        BoundedContextDescriptor {
            name: "users",
            focus: "Employes, administrateurs et roles",
        },
        BoundedContextDescriptor {
            name: "product",
            focus: "Catalogue de produits et offres",
        },
        BoundedContextDescriptor {
            name: "subscription",
            focus: "Abonnements et credits de temps",
        },
        BoundedContextDescriptor {
            name: "customer",
            focus: "Clients journaliers et abonnes",
        },
        BoundedContextDescriptor {
            name: "sales",
            focus: "Ventes, dettes et encaissement",
        },
        BoundedContextDescriptor {
            name: "session",
            focus: "Sessions poste, pauses et arrets",
        },
        BoundedContextDescriptor {
            name: "monitoring",
            focus: "Vue live et synthese operationnelle",
        },
        BoundedContextDescriptor {
            name: "reporting",
            focus: "Historique journalier et reporting",
        },
    ]
}

fn workspace_area_catalog() -> Vec<WorkspaceAreaView> {
    vec![
        WorkspaceAreaView {
            key: "auth",
            label: "Authentification",
            route: "/auth",
            bounded_context: "auth",
            maturity: "socle pret pour wiring Tauri",
            implemented_feature_count: 1,
            primary_action: "Brancher la connexion desktop et l'utilisateur courant",
            highlights: vec![
                "Support du contexte utilisateur courant et des roles applicatifs",
                "Base prevue pour convertir les erreurs metier en erreurs transport lisibles",
                "Le shell peut distinguer mode Tauri et fallback navigateur",
            ],
            operational_checks: vec![
                "Verifier l'identite courante au demarrage",
                "Bloquer les actions admin cote frontend et backend",
                "Tracer les echecs d'authentification en observabilite",
            ],
            metrics: vec![
                metric("Flux documentes", "1", "neutral"),
                metric("Commandes Tauri", "1", "success"),
                metric("Blocage principal", "JWT + roles", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "users",
            label: "Utilisateurs",
            route: "/users",
            bounded_context: "users",
            maturity: "ecran de pilotage branche au catalogue",
            implemented_feature_count: 1,
            primary_action: "Construire le CRUD utilisateur avec filtres compacts",
            highlights: vec![
                "Le flux cible couvre creation, edition, activation, desactivation et suppression",
                "Le panneau lateral de formulaire est standardise dans la documentation",
                "L'unicite de l'email et la gestion des roles sont deja explicitees",
            ],
            operational_checks: vec![
                "Prevoir recherche instantanee par nom, role et statut",
                "Conserver l'historique lors de la desactivation",
                "Retourner un payload d'erreur stable pour l'unicite email",
            ],
            metrics: vec![
                metric("Flux documentes", "1", "neutral"),
                metric("Cible UI", "liste + panneau", "success"),
                metric("Risque", "controle des roles", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "products",
            label: "Produits",
            route: "/products",
            bounded_context: "product",
            maturity: "referentiel cadre, CRUD a brancher",
            implemented_feature_count: 1,
            primary_action: "Livrer le catalogue produits et les filtres standards",
            highlights: vec![
                "Le referentiel alimente les ventes comptoir et les flux de session",
                "Les ecrans doivent rester compacts pour le poste caisse",
                "Le modele cible separe bien domaine, vues applicatives et DTO Tauri",
            ],
            operational_checks: vec![
                "Gerer activation et desactivation sans perte d'historique",
                "Normaliser les prix avant sauvegarde",
                "Rendre visible la confirmation d'enregistrement",
            ],
            metrics: vec![
                metric("Flux documentes", "1", "neutral"),
                metric("Dependance", "ventes", "warning"),
                metric("Etat UI", "standardise", "success"),
            ],
        },
        WorkspaceAreaView {
            key: "subscriptions",
            label: "Abonnements",
            route: "/subscriptions",
            bounded_context: "subscription",
            maturity: "grille fonctionnelle cartographiee",
            implemented_feature_count: 2,
            primary_action: "Implementer les offres et le credit de temps cumulable",
            highlights: vec![
                "Les abonnements doivent rester cumulables quand plusieurs ventes sont enchainees",
                "La conversion client vers abonne est documentee comme flux associe",
                "Le frontend devra expliciter le cumul dans les formulaires de vente",
            ],
            operational_checks: vec![
                "Valider les credits et durees en minutes",
                "Conserver une vue detail complete des offres",
                "Synchroniser la creation avec le referentiel clients",
            ],
            metrics: vec![
                metric("Flux documentes", "2", "neutral"),
                metric("Mot cle", "cumulable", "success"),
                metric("Risque", "conversion client", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "customers",
            label: "Clients",
            route: "/customers",
            bounded_context: "customer",
            maturity: "perimetre CRUD et archivage definis",
            implemented_feature_count: 3,
            primary_action: "Livrer le flux client journalier puis l'archivage",
            highlights: vec![
                "Les clients journaliers et les abonnes restent deux flux UI distincts",
                "La recherche ciblee est privilegiee sur la liste exhaustive",
                "Les dettes et conversions abonnements dependent de ce referentiel",
            ],
            operational_checks: vec![
                "Prevoir archivage sans destruction de l'historique",
                "Eviter les listes massives de clients historiques",
                "Brancher l'autocompletion dans ventes et sessions",
            ],
            metrics: vec![
                metric("Flux documentes", "3", "neutral"),
                metric("Pattern", "recherche ciblee", "success"),
                metric("Dependances", "ventes + sessions", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "sales",
            label: "Ventes",
            route: "/sales",
            bounded_context: "sales",
            maturity: "noyau de caisse cartographie",
            implemented_feature_count: 6,
            primary_action: "Assembler ventes, dettes, tarifs, factures et PDF",
            highlights: vec![
                "La meme grille tarifaire doit servir aux ventes de temps et aux sessions journalieres",
                "Le flux de dette doit etre disponible depuis toute vente",
                "La gestion facture couvre edition, cycle PDF et donnees societe",
            ],
            operational_checks: vec![
                "Retourner l'historique du jour par date ISO",
                "Traduire les types de vente en francais dans l'UI",
                "Garantir la conservation des montants appliques au moment du paiement",
            ],
            metrics: vec![
                metric("Flux documentes", "6", "neutral"),
                metric("Surface fonctionnelle", "elevee", "warning"),
                metric("Impact comptoir", "critique", "success"),
            ],
        },
        WorkspaceAreaView {
            key: "sessions",
            label: "Sessions",
            route: "/sessions",
            bounded_context: "session",
            maturity: "coeur temps de connexion detaille",
            implemented_feature_count: 4,
            primary_action: "Implementer compteur, pause, arret et encaissement",
            highlights: vec![
                "Les operations de compteur doivent rester fluides et lisibles au comptoir",
                "La vente produit depuis une session doit reutiliser le client courant",
                "La facturation depend de la meme grille que les ventes de temps",
            ],
            operational_checks: vec![
                "Traiter pause, reprise et arret sans perte de temps cumule",
                "Reproduire en modale le calcul backend de reference",
                "Rendre visible l'etat des sessions stoppees en attente de paiement",
            ],
            metrics: vec![
                metric("Flux documentes", "4", "neutral"),
                metric("Synchronisation", "temps reel", "warning"),
                metric("Dependance", "pricing", "success"),
            ],
        },
        WorkspaceAreaView {
            key: "monitoring",
            label: "Monitoring",
            route: "/monitoring",
            bounded_context: "monitoring",
            maturity: "tableau de bord live en preparation",
            implemented_feature_count: 2,
            primary_action: "Composer la vue jour live et la synthese financiere",
            highlights: vec![
                "Le dashboard shell consomme deja les donnees de bootstrap Tauri",
                "Les syntheses financieres doivent rester lisibles en un coup d'oeil",
                "Le monitoring sert d'agregat operationnel inter-contextes",
            ],
            operational_checks: vec![
                "Afficher les indicateurs jour sans navigation additionnelle",
                "Rafraichir les montants caisse, dettes et sessions actives",
                "Conserver un contrat stable pour les evenements frontend",
            ],
            metrics: vec![
                metric("Flux documentes", "2", "neutral"),
                metric("Etat actuel", "bootstrap live", "success"),
                metric("Suite", "agregations metier", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "reporting",
            label: "Reporting",
            route: "/reporting",
            bounded_context: "reporting",
            maturity: "historique et vues periodiques definis",
            implemented_feature_count: 2,
            primary_action: "Brancher l'historique jour et les rapports par periode",
            highlights: vec![
                "Les dates et heures affichees doivent suivre le format JJ/MM/AAAA HH:mm",
                "Le reporting reutilise les donnees de ventes, dettes et sessions",
                "Les tableaux doivent rester compacts meme avec du volume historique",
            ],
            operational_checks: vec![
                "Permettre la consultation de journees precedentes",
                "Ajouter les filtres de periode sans casser la lisibilite",
                "Verifier la cohesion avec le monitoring live",
            ],
            metrics: vec![
                metric("Flux documentes", "2", "neutral"),
                metric("Format date", "JJ/MM/AAAA HH:mm", "success"),
                metric("Dependance", "agregats historises", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "company",
            label: "Societe",
            route: "/company",
            bounded_context: "reporting",
            maturity: "referentiel administratif cadre",
            implemented_feature_count: 1,
            primary_action: "Saisir les donnees societe requises pour la facturation",
            highlights: vec![
                "Les informations societe alimentent la facture et le PDF",
                "La normalisation des champs avant sauvegarde est requise",
                "La confirmation d'enregistrement doit etre visible",
            ],
            operational_checks: vec![
                "Verifier raison sociale, identifiants et adresse",
                "Partager le referentiel avec l'ecran facture",
                "Bloquer les PDF tant que la societe est incomplete",
            ],
            metrics: vec![
                metric("Flux documentes", "1", "neutral"),
                metric("Utilisation", "facturation", "success"),
                metric("Blocage", "donnees manquantes", "warning"),
            ],
        },
        WorkspaceAreaView {
            key: "invoices",
            label: "Factures",
            route: "/invoices",
            bounded_context: "sales",
            maturity: "cycle facture et PDF decompose",
            implemented_feature_count: 2,
            primary_action: "Livrer l'editeur de facture et le cycle PDF",
            highlights: vec![
                "La facture est liee aux ventes et aux donnees societe",
                "Le cycle PDF couvre generation, regeneration et consultation",
                "Le frontend doit exposer clairement l'etat documentaire de chaque facture",
            ],
            operational_checks: vec![
                "Verifier le statut du PDF avant telechargement",
                "Historiser les transitions de cycle de vie",
                "Conserver le lien avec la vente source",
            ],
            metrics: vec![
                metric("Flux documentes", "2", "neutral"),
                metric("Dependances", "ventes + societe", "warning"),
                metric("Sortie", "PDF", "success"),
            ],
        },
    ]
}

fn feature_catalog() -> Vec<FeatureCatalogEntry> {
    vec![
        feature("F-001", "Authentication", "auth"),
        feature("F-002", "User management", "users"),
        feature("F-003", "Product management", "product"),
        feature("F-004", "Subscription management", "subscription"),
        feature("F-005", "Walk-in customer management", "customer"),
        feature("F-006", "Sales and pricing", "sales"),
        feature("F-007", "Session time tracking", "session"),
        feature("F-008", "Customer to subscriber conversion", "subscription"),
        feature("F-009", "Daily live coffee monitoring", "monitoring"),
        feature("F-010", "Daily history", "reporting"),
        feature("F-011", "Connection time pricing", "sales"),
        feature("F-012", "Customer debt management", "sales"),
        feature("F-013", "Session pause", "session"),
        feature(
            "F-014",
            "Operational monitoring financial summary",
            "monitoring",
        ),
        feature("F-015", "Historical reporting by period", "reporting"),
        feature("F-016", "Session counter operations", "session"),
        feature(
            "F-017",
            "Frontend observability and debug logging",
            "monitoring",
        ),
        feature(
            "F-018",
            "Backend observability and debug logging",
            "monitoring",
        ),
        feature(
            "F-019",
            "Frontend CRUD filter and panel standardization",
            "monitoring",
        ),
        feature("F-020", "Customer archiving", "customer"),
        feature(
            "F-020",
            "Session payment and stopped session sales",
            "session",
        ),
        feature("F-021", "Invoice manager", "sales"),
        feature("F-022", "Invoice PDF lifecycle", "sales"),
        feature("F-023", "Company management", "reporting"),
    ]
}

fn feature(
    code: &'static str,
    title: &'static str,
    bounded_context: &'static str,
) -> FeatureCatalogEntry {
    FeatureCatalogEntry {
        code,
        title,
        bounded_context,
        status: "mapped",
    }
}

fn metric(label: &'static str, value: &'static str, tone: &'static str) -> WorkspaceMetricView {
    WorkspaceMetricView { label, value, tone }
}

fn area_key_for_feature(code: &str, bounded_context: &str) -> &'static str {
    match (code, bounded_context) {
        ("F-001", _) => "auth",
        ("F-002", _) => "users",
        ("F-003", _) => "products",
        ("F-004", _) | ("F-008", _) => "subscriptions",
        ("F-005", _) | ("F-020", "customer") => "customers",
        ("F-006", _) | ("F-011", _) | ("F-012", _) | ("F-021", _) | ("F-022", _) => "sales",
        ("F-007", _) | ("F-013", _) | ("F-016", _) | ("F-020", "session") => "sessions",
        ("F-009", _) | ("F-014", _) | ("F-017", _) | ("F-018", _) | ("F-019", _) => "monitoring",
        ("F-010", _) | ("F-015", _) => "reporting",
        ("F-023", _) => "company",
        _ => "dashboard",
    }
}

fn document_path_for_feature(code: &str, title: &str) -> &'static str {
    match (code, title) {
        ("F-001", _) => "documentations/features/F-001-authentication.md",
        ("F-002", _) => "documentations/features/F-002-user-management.md",
        ("F-003", _) => "documentations/features/F-003-product-management.md",
        ("F-004", _) => "documentations/features/F-004-subscription-management.md",
        ("F-005", _) => "documentations/features/F-005-walk-in-customer-management.md",
        ("F-006", _) => "documentations/features/F-006-sales-and-princing.md",
        ("F-007", _) => "documentations/features/F-007-session-time-tracking.md",
        ("F-008", _) => "documentations/features/F-008-customer-to-subscriber-conversion.md",
        ("F-009", _) => "documentations/features/F-009-daily-live-coffee-monitoring.md",
        ("F-010", _) => "documentations/features/F-010-daily-history.md",
        ("F-011", _) => "documentations/features/F-011-connection-time-pricing.md",
        ("F-012", _) => "documentations/features/F-012-customer-debt-management.md",
        ("F-013", _) => "documentations/features/F-013-session-pause.md",
        ("F-014", _) => "documentations/features/F-014-operational-monitoring-financial-summary.md",
        ("F-015", _) => "documentations/features/F-015-historical-reporting-by-period.md",
        ("F-016", _) => "documentations/features/F-016-session-counter-operations.md",
        ("F-017", _) => "documentations/features/F-017-frontend-observability-and-debug-logging.md",
        ("F-018", _) => "documentations/features/F-018-backend-observability-and-debug-logging.md",
        ("F-019", _) => {
            "documentations/features/F-019-frontend-crud-filter-and-panel-standardization.md"
        }
        ("F-020", "Customer archiving") => "documentations/features/F-020-customer-archiving.md",
        ("F-020", "Session payment and stopped session sales") => {
            "documentations/features/F-020-session-payment-and-stopped-session-sales.md"
        }
        ("F-021", _) => "documentations/features/F-021-invoice-manager.md",
        ("F-022", _) => "documentations/features/F-022-invoice-pdf-lifecycle.md",
        ("F-023", _) => "documentations/features/F-023-company-management.md",
        _ => "documentations/features/README.md",
    }
}

#[cfg(test)]
mod tests {
    use super::GetBootstrapStateUseCase;

    #[test]
    fn returns_workspace_areas_and_mapped_features_for_shell_bootstrap() {
        let view = GetBootstrapStateUseCase::execute(false);

        assert_eq!(view.application_name, "CyberManager");
        assert!(view.features.len() >= 20);
        assert!(view.workspace_areas.iter().any(|area| area.key == "sales"));
        assert!(
            view.features
                .iter()
                .any(|feature| feature.document_path.ends_with("F-021-invoice-manager.md"))
        );
    }
}
