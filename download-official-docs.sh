#!/bin/bash
# Downloads the official Monopoly Junior rules PDFs from Hasbro into ./official-docs/
# The first two are the ones that https://en.wikipedia.org/wiki/Monopoly_Junior links to.
# Usage: ./download-official-docs.sh [--force]
#   --force  download again, even if the file is already there
set -uo pipefail
cd "$(dirname "$0")" || exit 1

Base="https://instructions.hasbro.com/api/download"
Dir="official-docs"
Force="${1:-}"
Failed=0
mkdir -p "$Dir"

while read -r Name Remote; do
	[ -n "$Name" ] || continue
	Out="$Dir/$Name"
	if [ -s "$Out" ] && [ "$Force" != "--force" ]; then
		echo "have  $Name"
		continue
	fi
	case "$Remote" in
		https://*) Url="$Remote" ;;
		*) Url="$Base/$Remote" ;;
	esac
	echo "get   $Name"
	if curl -fsSL --retry 2 -o "$Out.tmp" "$Url" </dev/null && [ "$(head -c 4 "$Out.tmp")" = "%PDF" ]; then
		mv -f "$Out.tmp" "$Out"
	else
		echo "FAIL  $Name ($Url)" >&2
		rm -f "$Out.tmp"
		Failed=$((Failed + 1))
	fi
done <<'LIST'
Monopoly_Jr_2006.pdf https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf
A6984_Town-Board-2013.pdf https://www.hasbro.com/common/documents/dad288661c4311ddbd0b0800200c9a66/E2F8495450569047F5D85567777BDBAE.pdf
F8562_Two-Sided-Board.pdf F8562_en-ca_monopoly-junior-board-game-2-sided-gameboard-2-games-in-1-monopoly-game-for-ages-4.pdf
A6984_Town-Board.pdf A6984_en-us_Monopoly-Junior-Game-Instructions.pdf
00441_Amusement-Park.pdf 00441_en-us_monopoly-junior-game.pdf
F5687_Bluey.pdf F5687_en-us_monopoly-junior-bluey-edition-board-game-for-kids-ages-5-and-up.pdf
F1656_Peppa-Pig.pdf F1656_en-us_monopoly-junior-peppa-pig-edition-board-game-for-2-4-players-for-kids-ages-5-and-up.pdf
F1717_Unicorn.pdf F1717_en-us_monopoly-junior-unicorn-edition-board-game-rules.pdf
E7496_Trolls-World-Tour.pdf E7496_en-us_monopoly-junior-dreamworks-trolls-world-tour-edition-board-game.pdf
B8618_Finding-Dory.pdf B8618_en-us_monopoly-junior-finding-dory.pdf
C1343_Cars-3.pdf C1343_en-sg_monopoly-junior-disney-pixar-cars-3-edition.pdf
E1781_Incredibles-2.pdf E1781_en-hk_monopoly-junior-game-disney-pixar-incredibles-2-edition.pdf
41468_Dign-Dinos.pdf 41468_en-us_monopoly-junior-dign-dinos-game.pdf
LIST

if [ "$Failed" -gt 0 ]; then
	echo "$Failed file(s) failed" >&2
	exit 1
fi
echo "All files are in ./$Dir/"
