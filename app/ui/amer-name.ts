/** Tequila's texts name the launcher. Here that is Amer Tequila, while its engine, its files and an earlier
 *  installation of it keep their own name. `source` is the English text: other languages are judged by it. */
const ITS_OWN = /(?:previous|older|another|from|pick|runs on) tequila|tequila (?:core|engine|runtime|folder|detected|tools|executable|settings\b)/i

export function amerName(text: string, source = text): string {
  return ITS_OWN.test(source) ? text : text.replace(/(?<!Amer )\bTEQUILA\b|(?<!Amer |[\\/.\w-])\bTequila\b(?![\w.-]*\.(?:exe|dll|ini))/g, 'Amer Tequila')
}
