# Template library

Official datasets are bundled with the app. Community datasets are distributed from the public GitHub catalog and imported into local storage. No account is required to download a template.

## Submit a community template

1. Export a dataset from Waifu Prompter. Remove personal information, secrets and any material you do not have permission to redistribute.
2. Fork the repository and create `templates/community/<your-github-handle>/<template-name>.json` (lowercase ASCII letters, digits, hyphens and underscores).
3. Add a unique catalog entry to `templates/index.json`. Use `kind: "community"`, your author name, a short description, category, semantic version, relative path and SHA-256 of the exact JSON file bytes. IDs must be globally unique, lowercase and at most 48 characters.
4. Compute the checksum with `sha256sum templates/community/<your-github-handle>/<template-name>.json` (PowerShell: `Get-FileHash -Algorithm SHA256 <path>`; lowercase the hash).
5. Run `npm run validate:templates` and open a pull request. Include the intended use and confirmation that you have redistribution rights under the repository license.

The maintainer reviews content, author attribution, licensing and quality. CI checks schema, paths, file size, checksums and catalog completeness; passing CI is not automatic approval. Do not submit private datasets. Community submissions are public and are not uploaded directly from the app.

## Catalog format

```json
{
  "schemaVersion": 1,
  "templates": [
    {
      "id": "example",
      "title": "Example template",
      "description": "A short description",
      "category": "Characters",
      "author": "your-handle",
      "version": "1.0.0",
      "kind": "community",
      "path": "community/your-handle/example.json",
      "sha256": "replace-with-the-64-character-lowercase-sha256"
    }
  ]
}
```

Datasets use the existing Waifu Prompter schema. Limit each file to 10 MB, 1–100 dropdowns, and 1–500 options per dropdown. When changing a template, update its checksum and version. Do not change existing IDs unnecessarily.

`npm run sync:data` regenerates the bundled official catalog in `ui/templates/`. Community files are fetched on demand and are not bundled. Imported copies are independent local datasets; updates never overwrite them automatically. Rename an installed copy in Data Manager before importing another version.
