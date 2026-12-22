import { describe, expect, it } from 'vitest';
import { splitBold } from './boldText';

describe('splitBold', () => {
	it('sépare les passages en gras du reste', () => {
		expect(splitBold('**À noter :** une **estimation** simple.')).toEqual([
			{ text: 'À noter :', bold: true },
			{ text: ' une ', bold: false },
			{ text: 'estimation', bold: true },
			{ text: ' simple.', bold: false }
		]);
	});

	it('garde un texte sans gras ou avec un marqueur non fermé', () => {
		expect(splitBold('simple')).toEqual([{ text: 'simple', bold: false }]);
		expect(splitBold('2 ** 3')).toEqual([{ text: '2 ** 3', bold: false }]);
		expect(splitBold('****')).toEqual([{ text: '****', bold: false }]);
		expect(splitBold('')).toEqual([]);
	});

	it('ne traite pas les balises HTML', () => {
		expect(splitBold('**<img src=x onerror=alert(1)>**')).toEqual([
			{ text: '<img src=x onerror=alert(1)>', bold: true }
		]);
	});
});
