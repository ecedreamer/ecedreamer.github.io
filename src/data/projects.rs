pub struct Project {
    pub title: &'static str,
    pub year: &'static str,
    pub kicker: &'static str,
    pub description: &'static str,
    pub stack: &'static [&'static str],
    pub repo: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        title: "RAG-based Chat App",
        year: "2026",
        kicker: "Full-stack AI document assistant",
        description: "Upload a text or Markdown document in the browser and ask questions grounded in it. Answers come from Google Gemini, embeddings live in Qdrant, and each browser keeps its own chat history with no login required. The backend is Rust with Axum 0.8, the interface is React 19, and the whole stack starts with a single docker compose up.",
        stack: &["Rust", "Axum", "React 19", "Google Gemini", "Qdrant", "Docker"],
        repo: "https://github.com/ecedreamer/rag-based-chatapp",
    },
    Project {
        title: "SQLite ReAct Agent",
        year: "2026",
        kicker: "Natural-language data analysis over SQLite",
        description: "A command-line agent in Rust that answers plain-English questions about a SQLite database. It runs a ReAct loop: the model reasons, chooses a tool such as describe_schema or query_database, and waits for the runner to execute it and return a real observation. The final answer is grounded in actual query results rather than generated from memory.",
        stack: &["Rust", "ReAct", "LLM tool use", "SQLite"],
        repo: "https://github.com/ecedreamer/data_analyst_agent",
    },
    Project {
        title: "LoginGuard",
        year: "2026",
        kicker: "User behavior analytics for login anomaly detection",
        description: "An engine that asks one question of every login: does this look normal for this particular user? Instead of static rules, it builds a behavioral profile for each user from their own history, combining autoencoders, sequential pattern models, and drift detection to flag anomalies. Ships with a CLI, a Python API, and a test suite.",
        stack: &["Python", "PyTorch", "Anomaly detection", "Drift detection"],
        repo: "https://github.com/ecedreamer/LoginGuard",
    },
    Project {
        title: "Hybrid Network Intrusion Detector",
        year: "2026",
        kicker: "CNN + LSTM classifier with an autoencoder for zero-day threats",
        description: "An end-to-end intrusion detection system. One model learns to classify known attacks from network flows; an autoencoder flags traffic that looks like nothing it was trained on. A FastAPI server classifies flows arriving over TCP, stores them in SQLite, and streams the results to a live React dashboard.",
        stack: &["Python", "PyTorch", "FastAPI", "React", "SQLite"],
        repo: "https://github.com/ecedreamer/network-intrusion-detector",
    },
    Project {
        title: "Software Design in Python",
        year: "2024",
        kicker: "Design patterns and SOLID principles, with working code",
        description: "A collection of design pattern and SOLID principle examples in Python, written alongside my articles so that each idea has runnable code next to it.",
        stack: &["Python", "Design patterns", "SOLID"],
        repo: "https://github.com/ecedreamer/SoftwareDesign",
    },
];
