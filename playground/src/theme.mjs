// Day and night mode: "system" (the default) follows the operating system's setting;
// "light" and "dark" are kept in localStorage. The head script applies a saved choice
// before the page draws, so there is no flash of the other theme.
const KEY = "zhiyin-theme";
const root = document.documentElement;
const buttons = [...document.querySelectorAll("[data-theme-choice]")];

function apply(choice) {
  if (choice === "light" || choice === "dark") root.dataset.theme = choice;
  else delete root.dataset.theme;
  for (const b of buttons) b.setAttribute("aria-pressed", String(b.dataset.themeChoice === (root.dataset.theme ?? "system")));
}

for (const b of buttons) {
  b.addEventListener("click", () => {
    const choice = b.dataset.themeChoice;
    try {
      if (choice === "system") localStorage.removeItem(KEY);
      else localStorage.setItem(KEY, choice);
    } catch {}
    apply(choice);
  });
}
apply(root.dataset.theme ?? "system");
