// Tab in the source box indents by two spaces, Shift+Tab takes them back. After Escape, Tab moves
// on to the next control as elsewhere on the page, so the keyboard alone can always leave the box.
const INDENT = "  ";

export function indentWithTab(source) {
  let leave = false;
  source.addEventListener("blur", () => (leave = false));
  source.addEventListener("keydown", (e) => {
    if (e.key === "Escape") leave = true;
    if (e.key !== "Tab") {
      if (e.key !== "Escape" && e.key !== "Shift") leave = false;
      return;
    }
    if (leave || e.ctrlKey || e.altKey || e.metaKey || e.isComposing) return;
    e.preventDefault();
    const { value, selectionStart: from, selectionEnd: to } = source;
    if (!e.shiftKey && !value.slice(from, to).includes("\n")) {
      insert(INDENT);
      return;
    }
    // Whole lines: every line the selection touches, but not one it only reaches the start of.
    const start = value.lastIndexOf("\n", from - 1) + 1;
    const last = to > from && value[to - 1] === "\n" ? to - 1 : to;
    const next = value.indexOf("\n", last);
    const end = next < 0 ? value.length : next;
    const lines = value.slice(start, end).split("\n");
    const changed = lines.map((line) => (e.shiftKey ? line.replace(/^( {1,2}|\t)/, "") : line && INDENT + line));
    const grown = changed.map((line, i) => line.length - lines[i].length);
    if (grown.every((n) => n === 0)) return;
    source.setSelectionRange(start, end);
    insert(changed.join("\n"));
    const total = grown.reduce((a, b) => a + b, 0);
    const first = Math.max(start, from === start && to > from ? start : from + grown[0]);
    source.setSelectionRange(first, Math.max(first, to + total));
  });

  // The browser's own edit, so that undo works and the page hears of it as of typing.
  function insert(text) {
    if (text === "") document.execCommand("delete");
    else document.execCommand("insertText", false, text);
  }
}
