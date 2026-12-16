import { education, roles } from '../data/experience'
import { SectionHead } from './SectionHead'

export function Experience() {
  return (
    <section className="section" id="experience" aria-labelledby="experience-title">
      <div className="container">
        <SectionHead index="04" title="Experience" id="experience-title" />

        <div className="roles">
          {roles.map((role) => (
            <article className="role" key={`${role.organization}-${role.title}`}>
              <div className="role-meta">
                <span className="role-period">{role.period}</span>
                {role.location ? <span className="role-location">{role.location}</span> : null}
              </div>
              <div className="role-body">
                <h3 className="role-title">{role.title}</h3>
                <p className="role-org">{role.organization}</p>
                <ul className="role-bullets">
                  {role.bullets.map((bullet) => (
                    <li key={bullet}>{bullet}</li>
                  ))}
                </ul>
                {role.stack ? (
                  <p className="role-stack">
                    <span className="sr-only">Technologies: </span>
                    {role.stack.join(' · ')}
                  </p>
                ) : null}
              </div>
            </article>
          ))}
        </div>

        <div className="education">
          <h3 className="subhead">Education</h3>
          <div className="education-list">
            {education.map((item) => (
              <div className="education-item" key={item.degree}>
                <div className="role-meta">
                  <span className="role-period">{item.period}</span>
                </div>
                <div className="education-body">
                  <p className="education-degree">{item.degree}</p>
                  <p className="education-school">{item.school}</p>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  )
}
