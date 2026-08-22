# Publishing the extension

How to ship `editors/vscode` to the Visual Studio Marketplace as the `alors`
extension under the `wenke` publisher. These notes stay out of the package
(see `.vscodeignore`).

## One-time setup

1. **Publisher** — create (or check) the `wenke` publisher at
   https://marketplace.visualstudio.com/manage. It must match `"publisher"`
   in `package.json`.
2. **Token** — create an Azure DevOps Personal Access Token at
   https://dev.azure.com → *User settings* → *Personal access tokens*:
   - Organization: *All accessible organizations*
   - Scopes: *Marketplace* → **Manage**
3. **`vsce`** — the packaging tool. It runs straight from `npx`, nothing to
   install:

   ```sh
   npx @vscode/vsce login wenke   # paste the token once; it is stored locally
   ```

## Cut a release

Bump and commit first; publishing only ships what is already committed
(same rule as the CLI's `alors publish` task).

```sh
cd editors/vscode

# 1. bump "version" in package.json, then commit it
# 2. check what will go into the package — README, LICENSE, syntaxes/,
#    language-configuration.json; no doc/ or *.vsix
npx @vscode/vsce ls

# 3. build the .vsix (gitignored) and try it locally
npx @vscode/vsce package
code --install-extension alors-<version>.vsix

# 4. publish to the marketplace
npx @vscode/vsce publish
```

The extension then appears at
https://marketplace.visualstudio.com/items?itemName=wenke.alors (give it a few
minutes to validate). Manage listings, stats and tokens at
https://marketplace.visualstudio.com/manage.

## References

- Marketplace: https://marketplace.visualstudio.com/vscode
- Publishing guide: https://code.visualstudio.com/api/working-with-extensions/publishing-extension
- Marketplace presentation (README, icon, badges):
  https://code.visualstudio.com/api/references/extension-manifest#marketplace-presentation-tips
