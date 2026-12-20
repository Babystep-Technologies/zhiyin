# Draft: install the `verovio` program in CI (for F36)

**Status: draft for Marshall.** `.github/workflows/verify.yml` is protected, so I have not changed it. Until it installs the `verovio` program, the main-branch job (`./verify`, which runs the new layer-7 check for `zy render`) fails on GitHub. Branch jobs run `./verify --no-render`, which skips the check, so they are not affected.

Add this step to `verify.yml`, after "Install the check tools" and before the verify steps. It builds Verovio 6.4.1 from source (the version `tools/requirements.txt` pins for Python), for the main job only, and caches the result so only the first run pays for the build:

```yaml
      - name: Cache the verovio program
        if: github.ref == 'refs/heads/main'
        id: verovio-cache
        uses: actions/cache@v4
        with:
          path: ~/.local
          key: verovio-6.4.1-${{ runner.os }}

      - name: Build the verovio program (for zy render)
        if: github.ref == 'refs/heads/main' && steps.verovio-cache.outputs.cache-hit != 'true'
        run: |
          git clone -q --depth 1 --branch version-6.4.1 https://github.com/rism-digital/verovio /tmp/verovio
          cmake -S /tmp/verovio/cmake -B /tmp/verovio/build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$HOME/.local" -DCMAKE_POLICY_VERSION_MINIMUM=3.5
          cmake --build /tmp/verovio/build -j4
          cmake --install /tmp/verovio/build

      - name: Put verovio on the PATH
        if: github.ref == 'refs/heads/main'
        run: echo "$HOME/.local/bin" >> "$GITHUB_PATH"
```

What I checked: on this Mac the same commands (with a build in the source folder) produce `verovio 6.4.1`, and an out-of-source configure with `cmake -S ... -B ...` works. I have not run it on GitHub's Ubuntu runner, so the first run there may need a fix (for example a missing build package). To approve: say so in your own words and I will add the step with `approved-by: Marshall`.
