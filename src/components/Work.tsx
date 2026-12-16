import { projects } from '../data/projects'
import { Arrow, SectionHead } from './SectionHead'

export function Work() {
  return (
    <section className="section" id="work" aria-labelledby="work-title">
      <div className="container">
        <SectionHead index="02" title="Selected work" id="work-title" />

        <div className="projects">
          {projects.map((project, i) => (
            <article className="project" key={project.title}>
              <span className="project-index" aria-hidden="true">
                {String(i + 1).padStart(2, '0')}
              </span>
              <div className="project-body">
                <div className="project-head">
                  <h3 className="project-title">{project.title}</h3>
                  <span className="project-year">{project.year}</span>
                </div>
                <p className="project-kicker">{project.kicker}</p>
                <p className="project-desc">{project.description}</p>
                <div className="project-foot">
                  <p className="project-stack">
                    <span className="sr-only">Built with: </span>
                    {project.stack.join(' / ')}
                  </p>
                  <a
                    className="text-link"
                    href={project.repo}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    Source on GitHub <Arrow />
                  </a>
                </div>
              </div>
            </article>
          ))}
        </div>

        <p className="section-more">
          More experiments and small utilities live on{' '}
          <a className="text-link" href="https://github.com/ecedreamer" target="_blank" rel="noopener noreferrer">
            GitHub <Arrow />
          </a>
        </p>
      </div>
    </section>
  )
}
