type SectionHeadProps = {
  index: string
  title: string
  id: string
}

export function SectionHead({ index, title, id }: SectionHeadProps) {
  return (
    <header className="section-head">
      <span className="section-index" aria-hidden="true">
        {index}
      </span>
      <h2 className="section-title" id={id}>
        {title}
      </h2>
      <span className="section-rule" aria-hidden="true" />
    </header>
  )
}

export function Arrow() {
  return (
    <span className="arrow" aria-hidden="true">
      ↗
    </span>
  )
}
