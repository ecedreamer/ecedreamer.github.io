export const profile = {
  name: 'Dipak Niroula',
  firstName: 'Dipak',
  lastName: 'Niroula',
  role: 'Software Engineer & Architect',
  location: 'Kathmandu, Nepal',
  email: 'sangit.niroula@gmail.com',
  phone: '+977 9849978896',
  currently: {
    title: 'Senior Software Engineer',
    company: 'Guardsix (formerly Logpoint)',
  },
  links: {
    github: 'https://github.com/ecedreamer',
    linkedin: 'https://www.linkedin.com/in/dipak-niroula-90b11610b/',
    youtube: 'https://www.youtube.com/@sangitniroula',
    source: 'https://github.com/ecedreamer/ecedreamer.github.io',
  },
} as const

export const toolkit: { label: string; items: string[] }[] = [
  {
    label: 'Languages',
    items: ['Python', 'Rust', 'Java', 'JavaScript', 'C', 'SQL'],
  },
  {
    label: 'Backend',
    items: ['Django', 'FastAPI', 'Starlette', 'Axum', 'Actix', 'React'],
  },
  {
    label: 'Data & messaging',
    items: ['Kafka', 'ZeroMQ', 'RabbitMQ', 'Lucene', 'Tantivy', 'Elasticsearch'],
  },
  {
    label: 'Storage',
    items: ['PostgreSQL', 'MySQL', 'SQLite', 'MongoDB', 'Redis', 'RocksDB'],
  },
  {
    label: 'ML & AI',
    items: ['PyTorch', 'scikit-learn', 'Pandas', 'Polars', 'RAG', 'LLM agents'],
  },
  {
    label: 'Infrastructure',
    items: [
      'Docker',
      'Kubernetes',
      'Jenkins',
      'GitHub Actions',
      'AWS (EC2, S3, Lambda, SQS/SNS)',
      'NGINX',
      'Terraform',
    ],
  },
]
