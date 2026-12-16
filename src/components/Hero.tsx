import { profile } from '../data/profile'
import { Arrow } from './SectionHead'

export function Hero() {
  return (
    <section className="hero" id="top" aria-labelledby="hero-title">
      <div className="container">
        <p className="eyebrow">
          <span className="eyebrow-dot" aria-hidden="true" />
          {profile.role} · {profile.location}
        </p>

        <h1 className="hero-title" id="hero-title">
          {profile.firstName} <em>{profile.lastName}</em>
        </h1>

        <div className="hero-body">
          <p className="hero-lead">
            I build backend systems that make sense of large amounts of data — ingestion
            pipelines, search and analytics engines, and the distributed services around
            them. Currently a Senior Software Engineer at Guardsix (formerly Logpoint).
          </p>

          <dl className="hero-facts">
            <div>
              <dt className="meta-label">Currently</dt>
              <dd className="meta-value">
                {profile.currently.title}, {profile.currently.company}
              </dd>
            </div>
            <div>
              <dt className="meta-label">Experience</dt>
              <dd className="meta-value">13+ years · Python, Rust, Java</dd>
            </div>
          </dl>
        </div>

        <ul className="hero-links" role="list" aria-label="Contact and profiles">
          <li>
            <a href={`mailto:${profile.email}`}>
              Email <Arrow />
            </a>
          </li>
          <li>
            <a href={profile.links.github} target="_blank" rel="noopener noreferrer">
              GitHub <Arrow />
            </a>
          </li>
          <li>
            <a href={profile.links.linkedin} target="_blank" rel="noopener noreferrer">
              LinkedIn <Arrow />
            </a>
          </li>
          <li>
            <a href={profile.links.youtube} target="_blank" rel="noopener noreferrer">
              YouTube <Arrow />
            </a>
          </li>
        </ul>
      </div>
    </section>
  )
}
