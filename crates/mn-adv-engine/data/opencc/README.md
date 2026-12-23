# Traditional Chinese conversion dictionaries

STPhrases, STCharacters, TWPhrases and TWVariants are from OpenCC,
as distributed by `opencc-python-reimplemented` 0.1.7 (Apache-2.0).
Upstream: https://github.com/BYVoid/OpenCC
Python distribution: https://github.com/yichen0831/opencc-python
See LICENSE.txt. The dictionaries are embedded, with no browser network request
or external translation service required.

The game applies longest-phrase-first Simplified → Traditional → Taiwan phrases
→ Taiwan variants to **display text only**. Game commands, actor/resource IDs,
jump labels, variables and save positions retain the Simplified source IDs.
UI-specific terminology is generated/reviewed separately with
`python tools/generate_traditional_ui.py`.
