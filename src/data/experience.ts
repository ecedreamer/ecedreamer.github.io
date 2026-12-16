export type Role = {
  title: string
  organization: string
  period: string
  location?: string
  bullets: string[]
  stack?: string[]
}

export const roles: Role[] = [
  {
    title: 'Senior Software Engineer',
    organization: 'Guardsix (formerly Logpoint)',
    period: 'Jan 2022 – Present',
    location: 'Kathmandu, Nepal',
    bullets: [
      'Work on the core SIEM engine: large-scale data ingestion and analytics pipelines that collect, process, store, index, and search security data.',
      'Technical lead for a behavioral analytics system — requirement analysis, architecture, proof of concept, implementation, and coordination with stakeholders.',
      'Build with Rust, Java, Python, and C, using Kafka, ZeroMQ, Lucene, ANTLR, Docker, and Jenkins.',
    ],
    stack: ['Rust', 'Java', 'Python', 'C', 'Kafka', 'ZeroMQ', 'Lucene', 'Docker'],
  },
  {
    title: 'Software Design Lecturer',
    organization: 'Softwarica College of IT and E-commerce',
    period: 'Mar 2024 – Sep 2024',
    location: 'Kathmandu, Nepal',
    bullets: [
      'Taught the Software Design module, connecting academic theory with the way software is designed and built in practice.',
    ],
    stack: ['Software design', 'Design patterns', 'Python'],
  },
  {
    title: 'Co-Founder & Lead Software Engineer',
    organization: 'Sarobar Technology Pvt. Ltd.',
    period: 'Dec 2016 – Jan 2022',
    location: 'Lalitpur, Nepal',
    bullets: [
      'Co-founded and scaled a software company delivering monoliths, microservices, and custom distributed systems for clients.',
      'Led a small engineering team across web applications, e-commerce platforms with integrated point-of-sale and delivery management, HRM, and LMS products.',
      'As Web Development Trainer (2016–2021), trained more than 1,000 developers in Python and Django, and mentored interns and working developers in Django and React.',
    ],
    stack: ['Python', 'Django', 'FastAPI', 'React', 'Flutter', 'RabbitMQ', 'Celery', 'Docker'],
  },
  {
    title: 'Part-time Lecturer',
    organization: 'Cosmos College of Management and Technology',
    period: 'Jul 2016 – Dec 2021',
    bullets: [
      'Taught computer and electronics engineering students, balancing theoretical foundations with hands-on lab work.',
    ],
  },
  {
    title: 'Software Engineer',
    organization: 'Prixa Technology Pvt. Ltd.',
    period: 'Jul 2016 – Dec 2016',
    bullets: [
      'Built enterprise HRM and e-commerce systems with Python and Django, and integrated conversational interfaces using Google Dialogflow.',
    ],
    stack: ['Python', 'Django', 'Dialogflow'],
  },
  {
    title: 'Co-founder & Electronics Engineer',
    organization: 'RAIT Pvt. Ltd.',
    period: 'Apr 2015 – Jul 2016',
    bullets: [
      'Hardware-education startup: built lab training equipment and programmed embedded systems for schools, working with IoT and microcontrollers.',
    ],
  },
]

export type Education = {
  degree: string
  school: string
  period: string
}

export const education: Education[] = [
  {
    degree: 'B.E. Electronics & Communication Engineering',
    school: 'Cosmos College of Management & Technology, Pokhara University',
    period: '2012 – 2016',
  },
  {
    degree: 'M.Sc. Computer Science (postgraduate coursework)',
    school: 'Nepal College of Information Technology, Pokhara University',
    period: '2018 – 2020',
  },
]
