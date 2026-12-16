import { profile } from '../data/profile'
import { Arrow, SectionHead } from './SectionHead'

const year = new Date().getFullYear()

const footerLinks = [
  { href: profile.links.github, label: 'GitHub' },
  { href: profile.links.linkedin, label: 'LinkedIn' },
  { href: profile.links.youtube, label: 'YouTube' },
  { href: `mailto:${profile.email}`, label: 'Email' },
  { href: profile.links.source, label: 'Source' },
]

export function Contact() {
  return (
    <div className="closing">
      <section className="section contact" id="contact" aria-labelledby="contact-title">
        <div className="container">
          <SectionHead index="05" title="Contact" id="contact-title" />

          <div className="contact-body">
            <p className="contact-lead">
              I&rsquo;m always happy to talk about backend architecture, data platforms, Rust, or
              practical AI engineering — and I&rsquo;m open to hearing about interesting problems.
              Email is the best way to reach me.
            </p>

            <a className="contact-email" href={`mailto:${profile.email}`}>
              {profile.email}
              <Arrow />
            </a>

            <p className="contact-meta">
              <span>{profile.phone}</span>
              <span aria-hidden="true">·</span>
              <span>{profile.location}</span>
            </p>
          </div>
        </div>
      </section>

      <footer className="site-footer">
        <div className="container footer-inner">
          <p>
            © {year} {profile.name}. Built with React and Vite.
          </p>
          <ul className="footer-links" role="list" aria-label="Elsewhere">
            {footerLinks.map((link) => (
              <li key={link.label}>
                <a
                  href={link.href}
                  {...(link.href.startsWith('http')
                    ? { target: '_blank', rel: 'noopener noreferrer' }
                    : {})}
                >
                  {link.label}
                </a>
              </li>
            ))}
          </ul>
        </div>
      </footer>
    </div>
  )
}
