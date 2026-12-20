import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import { defineConfig } from "eslint/config";
import tseslint from "typescript-eslint";

export default defineConfig({
  files: ["src/**/*.{ts,tsx}"],
  extends: [
    js.configs.recommended,
    tseslint.configs.recommendedTypeChecked,
    reactHooks.configs.flat.recommended,
  ],
  languageOptions: {
    parserOptions: { projectService: true },
  },
  rules: {
    // Prop types use method syntax (`onSave(): void`), which this rule flags
    // on every destructured prop.
    "@typescript-eslint/unbound-method": "off",
    // Hooks load their data from Rust in an effect, which this rule flags.
    "react-hooks/set-state-in-effect": "off",
  },
});
