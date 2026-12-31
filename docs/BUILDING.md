# Compiler sous Windows

Il faut Git, Bun, Python 3.12, Rust (chaîne MSVC), Visual Studio Build Tools avec « Développement Desktop en C++ »,
et Strawberry Perl. Gardez l'éditeur de liens MSVC avant celui de Git dans le `PATH`.

```powershell
# Interface et tests
.\scripts\Build-Windows.ps1

# Interface, tests et programme
.\scripts\Build-Windows.ps1 -BuildExecutable
```

Le résultat est dans `artifacts/windows/` : le programme, `BUILD.json` (commit et versions des outils),
`SHA256SUMS.txt` et `LICENSES.zip`. GitHub Actions lance le même script
([windows.yml](../.github/workflows/windows.yml)).

Les tests n'utilisent ni iPhone, ni iPad, ni Apple Watch : l'installation se vérifie à la main.
