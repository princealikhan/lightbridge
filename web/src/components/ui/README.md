# Affect UI components

These files are copied from [Affect UI](https://www.affectui.com/components), which is free and open source (MIT).
Each file is self-contained and brings its own styles.

Do not edit them by hand. To update one, or add another, download it again:

```sh
curl -s https://www.affectui.com/r/button.json | python3 -c "import json,sys; print(json.load(sys.stdin)['files'][0]['content'], end='')" > button.tsx
```

Only the free components are used. Colours, radius and font are set once through the `--aui-*` variables in `../../styles.css`.
