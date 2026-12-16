import portrait from '../assets/profile.jpg'
import { profile, toolkit } from '../data/profile'
import { SectionHead } from './SectionHead'

export function About() {
  return (
    <section className="section" id="about" aria-labelledby="about-title">
      <div className="container">
        <SectionHead index="01" title="About" id="about-title" />

        <div className="about-grid">
          <div className="prose">
            <p className="prose-lead">
              I&rsquo;m a software engineer based in {profile.location.split(',')[0]}. For more than
              thirteen years I&rsquo;ve been building backend software — mostly data-heavy systems
              where reliability and speed both matter.
            </p>
            <p>
              Today I work on the core SIEM engine at Guardsix (formerly Logpoint), where I focus
              on large-scale data ingestion and analytics pipelines, and where I led the design
              and delivery of a behavioral analytics system. Day to day that means Rust, Java,
              Python, and C, wired together with Kafka, ZeroMQ, and Lucene — and a lot of Docker.
            </p>
            <p>
              Before that I co-founded Sarobar Technology and led its engineering team for five
              years, building custom web and distributed systems with Django, FastAPI, React, and
              Flutter. I&rsquo;ve also taught: software design at Softwarica College, computer and
              electronics engineering at Cosmos College, and Python and Django to more than a
              thousand developers through training programmes.
            </p>
            <p>
              Away from work I write about Python and software design, and I build open-source
              projects to learn new tools properly — lately RAG applications, LLM agents, and
              anomaly detection.
            </p>
          </div>

          <figure className="portrait">
            <img
              src={portrait}
              alt={`Portrait of ${profile.name}`}
              width={640}
              height={640}
              loading="lazy"
            />
            <figcaption>{profile.location}</figcaption>
          </figure>
        </div>

        <div className="toolkit">
          <h3 className="toolkit-title">Toolkit</h3>
          <dl className="toolkit-list">
            {toolkit.map((group) => (
              <div className="toolkit-row" key={group.label}>
                <dt>{group.label}</dt>
                <dd>{group.items.join(' · ')}</dd>
              </div>
            ))}
          </dl>
        </div>
      </div>
    </section>
  )
}
