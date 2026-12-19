use dioxus::prelude::*;

/// Renders ```mermaid fenced code blocks in the current article into SVG diagrams.
///
/// Mounted with `key: "{post.slug}"` so it runs again when navigating between posts.
/// When an article has no Mermaid blocks this does nothing and loads no script.
/// Mermaid itself is self-hosted (`/vendor/mermaid.min.js`) and only fetched on
/// pages that actually contain a diagram.
#[component]
pub fn MermaidLoader(slug: &'static str) -> Element {
    let _ = slug;
    use_effect(|| {
        document::eval(MERMAID_JS);
    });
    rsx! {}
}

const MERMAID_JS: &str = r#"
(async () => {
  // Task-list checkboxes are rendered disabled with no label — give each one an
  // accessible name derived from its list item text.
  document.querySelectorAll('.post-body li > input[type="checkbox"]').forEach((box) => {
    const text = (box.parentElement && box.parentElement.textContent ? box.parentElement.textContent : '').trim();
    if (text && !box.getAttribute('aria-label')) box.setAttribute('aria-label', text);
  });

  const blocks = Array.from(document.querySelectorAll('.post-body pre > code.language-mermaid'));
  if (!blocks.length) return;

  // Turn each fenced block into a diagram container (kept hidden by CSS until rendered).
  const holders = [];
  for (const code of blocks) {
    const pre = code.parentElement;
    if (!pre) continue;
    const holder = document.createElement('div');
    holder.className = 'mermaid';
    holder.textContent = (code.textContent || '').trim();
    pre.replaceWith(holder);
    holders.push(holder);
  }

  const loadMermaid = () => new Promise((resolve, reject) => {
    if (window.mermaid) { resolve(window.mermaid); return; }
    const existing = document.querySelector('script[data-mermaid]');
    if (existing) {
      existing.addEventListener('load', () => resolve(window.mermaid));
      existing.addEventListener('error', () => reject(new Error('mermaid failed to load')));
      return;
    }
    const script = document.createElement('script');
    script.src = '/vendor/mermaid.min.js';
    script.async = true;
    script.setAttribute('data-mermaid', 'true');
    script.addEventListener('load', () => resolve(window.mermaid));
    script.addEventListener('error', () => reject(new Error('mermaid failed to load')));
    document.head.appendChild(script);
  });

  try {
    const mermaid = await loadMermaid();
    if (!mermaid) throw new Error('mermaid unavailable');

    mermaid.initialize({
      startOnLoad: false,
      securityLevel: 'strict',
      theme: 'classic',
      fontFamily: "'Inter Variable', system-ui, -apple-system, sans-serif",
      themeVariables: {
        background: '#f8f5ef',
        fontSize: '14.5px',
        primaryColor: '#ece7dc',
        primaryTextColor: '#1b1a17',
        primaryBorderColor: '#8f8878',
        lineColor: '#6b665c',
        textColor: '#1b1a17',
        secondaryColor: '#f1ddd3',
        tertiaryColor: '#f4f1ea',
        mainBkg: '#ece7dc',
        nodeBorder: '#8f8878',
        clusterBkg: '#f0ece2',
        clusterBorder: '#b3ac9b',
        titleColor: '#1b1a17',
        edgeLabelBackground: '#f8f5ef',
        actorBkg: '#ece7dc',
        actorBorder: '#6b665c',
        actorTextColor: '#1b1a17',
        actorLineColor: '#b3ac9b',
        signalColor: '#35322c',
        signalTextColor: '#1b1a17',
        labelBoxBkgColor: '#ece7dc',
        labelBoxBorderColor: '#8f8878',
        labelTextColor: '#1b1a17',
        loopTextColor: '#35322c',
        activationBkgColor: '#f1ddd3',
        activationBorderColor: '#a9431f',
        sequenceNumberColor: '#f4f1ea',
        noteBkgColor: '#f1ddd3',
        noteTextColor: '#1b1a17',
        noteBorderColor: '#c98f77'
      },
      flowchart: { curve: 'basis', padding: 10, nodeSpacing: 24, rankSpacing: 34, wrappingWidth: 260, useMaxWidth: false },
      sequence: { useMaxWidth: false, wrap: true, width: 110, actorMargin: 26, messageMargin: 30, mirrorActors: false }
    });

    const live = holders.filter((el) => el.isConnected);
    if (live.length) await mermaid.run({ nodes: live });
    for (const el of live) {
      const svg = el.querySelector('svg');
      if (svg) {
        // The caption right after the diagram becomes the SVG's accessible name.
        const next = el.nextElementSibling;
        const caption = next && next.classList.contains('figure-caption') ? next.textContent.trim() : '';
        svg.setAttribute('role', 'img');
        svg.setAttribute('aria-label', caption || 'Diagram');
      }
      if (svg && svg.viewBox && svg.viewBox.baseVal) {
        const vb = svg.viewBox.baseVal;
        if (vb.width > 0 && vb.height > 0) {
          // Keep the diagram at its natural size; the container scrolls horizontally
          // on narrow screens instead of shrinking the text into illegibility.
          const w = Math.ceil(vb.width);
          const h = Math.ceil(vb.height);
          svg.setAttribute('width', w);
          svg.setAttribute('height', h);
          svg.style.width = w + 'px';
          svg.style.height = h + 'px';
          svg.style.maxWidth = 'none';
        }
      }
      el.classList.add('is-rendered');
    }
  } catch (err) {
    console.error('Mermaid rendering failed', err);
    for (const el of holders) el.classList.add('is-error');
  }
})();
"#;
