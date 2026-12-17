# Publishing the extension

Releases go up by hand: build the `.vsix`, then upload it on the Marketplace
manage page. The extension is `wenke.alors`. These notes stay out of the
package (see `.vscodeignore`).

## Each release

1. **Bump** `"version"` in `package.json` and commit it. The Marketplace
   rejects a version that already exists.

2. **Build** the package (gitignored) and check what went in — it should be
   `package.json`, `language-configuration.json`, `icon.png`, `README.md`,
   `LICENSE`, `syntaxes/` and both file icons in `icons/`. The `doc/` folder
   and the Marketplace icon source (`icon.svg`) stay out of the package.

   ```sh
   cd editors/vscode
   npx @vscode/vsce ls
   npx @vscode/vsce package        # -> alors-<version>.vsix
   ```

3. **Try it** locally if anything visible changed:

   ```sh
   code --install-extension alors-<version>.vsix
   ```

4. **Upload** at https://marketplace.visualstudio.com/manage/publishers/wenke —
   on the `alors` row, `…` → *Update* → pick the `.vsix`. (A brand-new
   extension would be *New extension → Visual Studio Code* instead.)

5. **Check** after a few minutes of validation:
   https://marketplace.visualstudio.com/items?itemName=wenke.alors

## Links

- Manage (upload, stats): https://marketplace.visualstudio.com/manage/publishers/wenke
- Listing: https://marketplace.visualstudio.com/items?itemName=wenke.alors
- Marketplace presentation tips (README, icon, badges):
  https://code.visualstudio.com/api/references/extension-manifest#marketplace-presentation-tips
