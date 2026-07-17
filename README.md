
# Zed Axaml Support

**Adds Avalonia UI xaml support**

---

> Requires:
> - axsg-lsp to be installed:
  `dotnet tool install --global XamlToCSharpGenerator.LanguageServer.Tool --version x.y.z`

For some reason, Zed doesn't allows to add custom lsp's via settings.json or anything else.
Custom language servers has to have an extension for them to work

So this is it. Just a simple extension, that connects axsg-lsp to Zed editor.

It does not installs any lsp's by itself and does not supports any other lsp's rather than axsg-lsp.

### Credits

[axsg-lsp by wieslawsoltes](https://github.com/wieslawsoltes/XamlToCSharpGenerator)
