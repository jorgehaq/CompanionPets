---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
kind: shell
origen: chat
---

# 016: origin-del-repo-creado-por-jorge-no-se-toca-main

```bash
set -euo pipefail
cd /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
# origin del repo creado por Jorge; no se toca main
git remote remove origin 2>/dev/null || true
git remote add origin git@github.com:jorgehaq/CompanionPets.git
git add -A
if ! git diff --cached --quiet; then
  git commit -m "chore: punto de partida del proyecto CompanionPets"
fi
git push -u origin HEAD
echo "--- verificacion ---"
git remote -v
git ls-remote --heads origin
git status -sb | head -3
```
