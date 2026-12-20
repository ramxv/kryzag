// The commit conventions are explained in CONTRIBUTING.md. Keep both in step.
export default {
  extends: ["@commitlint/config-conventional"],
  rules: {
    "type-enum": [
      2,
      "always",
      [
        "feat",
        "fix",
        "perf",
        "refactor",
        "style",
        "docs",
        "test",
        "build",
        "ci",
        "chore",
        "revert",
      ],
    ],
    "scope-enum": [
      2,
      "always",
      [
        // Feature modules
        "timer",
        "sessions",
        "presets",
        "history",
        "preferences",
        "music",
        // Shared parts of the app
        "ui",
        "window",
        "frontend",
        "backend",
        "database",
        // Around the app
        "site",
        "bundle",
        "deps",
        "release",
      ],
    ],
    // A breaking change needs both the `!` and the `BREAKING CHANGE:` footer.
    "breaking-change-exclamation-mark": [2, "always"],
  },
};
