import { articles } from '../data/writing'
import { Arrow, SectionHead } from './SectionHead'

export function Writing() {
  return (
    <section className="section" id="writing" aria-labelledby="writing-title">
      <div className="container">
        <SectionHead index="03" title="Writing" id="writing-title" />

        <p className="section-intro">
          I write about Python, software design, and the ideas I&rsquo;m learning by building.
          These were published on LinkedIn.
        </p>

        <ol className="articles" role="list">
          {articles.map((article) => (
            <li key={article.url}>
              <a
                className="article"
                href={article.url}
                target="_blank"
                rel="noopener noreferrer"
              >
                <time className="article-date" dateTime={article.dateTime}>
                  {article.date}
                </time>
                <span className="article-title">{article.title}</span>
                <Arrow />
              </a>
            </li>
          ))}
        </ol>
      </div>
    </section>
  )
}
