# Dipak Niroula — Personal Website

A static personal portfolio built with **React 19**, **Vite**, and **TypeScript**, styled with
hand-written CSS, and deployed to **GitHub Pages** via GitHub Actions.

Live URL (after first deploy): <https://ecedreamer.github.io/>

## Design notes

- Editorial style: warm paper background, near-black ink, one rust accent, serif display type
  (Newsreader), sans body (Inter), and monospace metadata (JetBrains Mono).
- Fonts are self-hosted through `@fontsource-variable`, so the site has no third-party requests.
- No UI framework, no animation library, no router — the site is a single page with anchor links.
- Single page sections: Hero, About + Toolkit, Selected Work, Writing, Experience + Education, Contact.

## Local development

Requires Node.js 20.19+ (or 22.12+).

```bash
npm install
npm run dev       # start dev server at http://localhost:5173
npm run build     # type-check and build to dist/
npm run preview   # serve the production build locally
npm run lint      # oxlint
```

## Editing content

All content lives in typed data files. You do not need to touch layout or CSS to update the site.

| File | What it holds |
| --- | --- |
| `src/data/profile.ts` | Name, role, location, email, phone, social links, toolkit rows |
| `src/data/projects.ts` | Selected work entries (title, year, kicker, description, stack, repo link) |
| `src/data/writing.ts` | Article list (title, date, URL) |
| `src/data/experience.ts` | Roles, bullets, tech stacks, education |
| `src/assets/profile.jpg` | Portrait photo (640×640) |

Section copy (About paragraphs, hero lead, contact text) lives in the components under
`src/components/`.

## Project structure

```
.github/workflows/deploy.yml   GitHub Pages deployment workflow
public/favicon.svg             Monogram favicon
public/robots.txt, sitemap.xml Crawler and sitemap files
src/assets/profile.jpg         Portrait photo
src/components/                Header, Hero, About, Work, Writing, Experience, Contact, SectionHead
src/data/                      Typed content files
src/styles/global.css          All styles (design tokens, layout, responsive rules)
index.html                     Title, description, Open Graph and Twitter meta tags
```

## Deploying to GitHub Pages

This repo includes `.github/workflows/deploy.yml`, which builds the site and publishes `dist/`
with the official GitHub Pages actions on every push to `main`.

1. Create a **public** repository named `ecedreamer.github.io` on GitHub (do not add a README,
   `.gitignore`, or license — keep it empty).
2. Push this project to it:

   ```bash
   git remote add origin git@github.com:ecedreamer/ecedreamer.github.io.git
   git push -u origin main
   ```

3. On GitHub, open **Settings → Pages** and set **Build and deployment → Source** to
   **GitHub Actions**.
4. The **Deploy to GitHub Pages** workflow runs on the push. If it ran before Pages was enabled,
   open the **Actions** tab and re-run the workflow (or push an empty commit).
5. The site is live at <https://ecedreamer.github.io/>.

> Using a different repository name (for example `portfolio`)? Then the site is served from
> `https://ecedreamer.github.io/portfolio/`. Set `base: '/portfolio/'` in `vite.config.ts` so asset
> URLs resolve correctly.

## Custom domain (`dipakniroula.com.np`)

1. Create `public/CNAME` containing exactly `dipakniroula.com.np`.
2. At your DNS provider, point the apex domain to GitHub Pages with `A` records for
   `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153`, and add a `CNAME`
   record for `www` pointing to `ecedreamer.github.io`.
3. On GitHub, go to **Settings → Pages → Custom domain**, enter `dipakniroula.com.np`, save, and
   enable **Enforce HTTPS** once the certificate is issued.
4. Update the `canonical` and `og:url` URLs in `index.html`, and the URLs in `public/robots.txt`
   and `public/sitemap.xml`, to `https://dipakniroula.com.np/`.
