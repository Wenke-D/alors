# Publishing the extension

GitHub Actions publishes `wenke.alors` to the Visual Studio Marketplace using
[Trusted Publishing](https://code.visualstudio.com/api/working-with-extensions/publishing-extension#publish-with-github-actions-and-trusted-publishing).
The policy on publisher `wenke` must match repository `Wenke-D/alors` and
workflow `publish-vscode.yml`. Leave the environment field empty.

## Each release

1. **Bump** `"version"` in `package.json` and commit it. The Marketplace
   rejects a version that already exists.

2. **Build** the package (gitignored) and check what went in — it should be
   `package.json`, `language-configuration.json`, `icon.png`, `README.md`,
   `LICENSE`, `syntaxes/` and both file icons in `icons/`. The `doc/` folder
   and the Marketplace icon source (`icon.svg`) stay out of the package.

   ```sh
   cd editors/vscode
   npx @vscode/vsce@4.1.1 ls
   npx @vscode/vsce@4.1.1 package
   ```

3. **Try it** locally if anything visible changed:

   ```sh
   code --install-extension alors-<version>.vsix
   ```

4. **Publish** from the repository root on a clean `main` branch with
   `alors publish vscode`. This pushes `main` and a `vscode-v<version>` tag.
   The [workflow](../../../.github/workflows/publish-vscode.yml) checks the
   tag against `package.json` and publishes from the tagged source using OIDC.
   Follow the [run](https://github.com/Wenke-D/alors/actions/workflows/publish-vscode.yml).

5. **Check** after a few minutes of validation:
   https://marketplace.visualstudio.com/items?itemName=wenke.alors

## Links

- Manage (upload, stats): https://marketplace.visualstudio.com/manage/publishers/wenke
- Listing: https://marketplace.visualstudio.com/items?itemName=wenke.alors
- Marketplace presentation tips (README, icon, badges):
  https://code.visualstudio.com/api/references/extension-manifest#marketplace-presentation-tips
