# Kryzag landing page

A static [Astro](https://astro.build) site for Kryzag. A small script, with no framework, makes the session clock, the timeline and Zen mode interactive; without it the page shows an example session.

```sh
bun install
bun run dev      # http://localhost:4321
bun run build    # output in dist/
bun run preview
```

The app icon in `src/assets/` and `public/` is copied from `../src-tauri/icons/dark/`.
