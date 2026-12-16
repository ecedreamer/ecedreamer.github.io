import { profile } from '../data/profile'

const navItems = [
  { href: '#work', label: 'Work' },
  { href: '#writing', label: 'Writing' },
  { href: '#experience', label: 'Experience' },
  { href: '#contact', label: 'Contact' },
]

export function Header() {
  return (
    <header className="site-header">
      <div className="container header-inner">
        <a className="brand" href="#top" aria-label={`${profile.name} — back to top`}>
          {profile.name}
          <span className="brand-dot" aria-hidden="true">
            .
          </span>
        </a>
        <nav aria-label="Primary">
          <ul className="nav-list" role="list">
            {navItems.map((item) => (
              <li key={item.href}>
                <a href={item.href}>{item.label}</a>
              </li>
            ))}
          </ul>
        </nav>
      </div>
    </header>
  )
}
