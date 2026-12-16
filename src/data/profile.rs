pub const NAME: &str = "Dipak Niroula";
pub const FIRST_NAME: &str = "Dipak";
pub const LAST_NAME: &str = "Niroula";
pub const ROLE: &str = "Software Engineer & Architect";
pub const LOCATION: &str = "Kathmandu, Nepal";
pub const CITY: &str = "Kathmandu";
pub const EMAIL: &str = "sangit.niroula@gmail.com";
pub const PHONE: &str = "+977 9849978896";
pub const CURRENT_TITLE: &str = "Senior Software Engineer";
pub const CURRENT_COMPANY: &str = "Guardsix (formerly Logpoint)";
pub const YEAR: &str = "2026";

pub const GITHUB: &str = "https://github.com/ecedreamer";
pub const LINKEDIN: &str = "https://www.linkedin.com/in/dipak-niroula-90b11610b/";
pub const YOUTUBE: &str = "https://www.youtube.com/@sangitniroula";
pub const SOURCE: &str = "https://github.com/ecedreamer/ecedreamer.github.io";

pub struct ToolkitGroup {
    pub label: &'static str,
    pub items: &'static [&'static str],
}

pub const TOOLKIT: &[ToolkitGroup] = &[
    ToolkitGroup {
        label: "Languages",
        items: &["Python", "Rust", "Java", "JavaScript", "C", "SQL"],
    },
    ToolkitGroup {
        label: "Backend",
        items: &["Django", "FastAPI", "Starlette", "Axum", "Actix", "React"],
    },
    ToolkitGroup {
        label: "Data & messaging",
        items: &["Kafka", "ZeroMQ", "RabbitMQ", "Lucene", "Tantivy", "Elasticsearch"],
    },
    ToolkitGroup {
        label: "Storage",
        items: &["PostgreSQL", "MySQL", "SQLite", "MongoDB", "Redis", "RocksDB"],
    },
    ToolkitGroup {
        label: "ML & AI",
        items: &["PyTorch", "scikit-learn", "Pandas", "Polars", "RAG", "LLM agents"],
    },
    ToolkitGroup {
        label: "Infrastructure",
        items: &[
            "Docker",
            "Kubernetes",
            "Jenkins",
            "GitHub Actions",
            "AWS (EC2, S3, Lambda, SQS/SNS)",
            "NGINX",
            "Terraform",
        ],
    },
];
