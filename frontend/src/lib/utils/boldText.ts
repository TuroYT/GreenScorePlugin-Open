export interface TextPart {
	text: string;
	bold: boolean;
}

/**
 * Découpe une traduction où les passages en gras sont écrits `**ainsi**`.
 * Le texte est affiché tel quel par Svelte : aucune balise HTML n'est interprétée.
 */
export function splitBold(text: string): TextPart[] {
	return text
		.split(/\*\*(.+?)\*\*/s)
		.map((part, index) => ({ text: part, bold: index % 2 === 1 }))
		.filter((part) => part.text !== '');
}
