# zhiyin (知音)

A text language for music. One `.zy` source file compiles to an engraved score (MusicXML) and to sound (MIDI).

```
melody: C4/4 D E F
```

## Install

```sh
curl -fsSL https://zhiyin-lang.org/install.sh | sh
zy play 'C4/4 C G G | A A G/2 | F/4 F E E | D D C/2'
```

On Windows, in PowerShell: `powershell -ExecutionPolicy Bypass -c "irm https://zhiyin-lang.org/install.ps1 | iex"`. Every version is on the [releases page](https://github.com/Babystep-Technologies/zhiyin/releases). This is an alpha: a later 0.x version may change the language.

Status: pre-release (0.x). Work is organised in versions; each version's contract and progress live in `loops/<version>/`.

## Licence

MIT, see [LICENSE](LICENSE). The description of the language in `spec/` is under CC BY 4.0, see [spec/LICENSE](spec/LICENSE). The libraries inside `zy` and their licences are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), and the sounds in [NOTICE](NOTICE).
