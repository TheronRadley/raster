# Glossary

- **Buffer:** an open document with editing history and file state. A buffer
  can appear in more than one view.
- **Byte offset:** a position in the document's UTF-8 bytes. Valid edit
  boundaries must not split a UTF-8 character.
- **Rope:** a tree-backed text structure that supports edits and inexpensive
  shared snapshots without copying an entire file on each edit.
- **Grapheme cluster:** a user-perceived character, which can contain multiple
  Unicode code points, such as a letter and combining accent.
- **Display column:** a terminal cell position; tabs, emoji and wide characters
  may occupy a different number of cells than bytes or code points.
- **Selection:** an anchor and a head defining a range, or a caret when both
  positions coincide.
- **Transaction:** a group of edits applied as one operation, with inverse edits
  for undo.
- **View:** a pane displaying a buffer with its own viewport and focus state.
- **Recovery snapshot:** a local copy of unsaved text for crash recovery;
  unlike session metadata, it contains document contents.
- **LSP:** Language Server Protocol, used to communicate with a separately
  configured language server over JSON-RPC.
