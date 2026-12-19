export function projectNameError(name: string): string {
  if (!name) return "请输入项目名称。";
  if (!name.trim()) return "项目名称不能为空。";
  if (name === "." || name === "..") return "项目名称不能为「.」或「..」。";
  if (name.startsWith(" ")) return "项目名称不能以空格开头。";
  if (name.endsWith(" ")) return "项目名称不能以空格结尾。";
  if (name.endsWith(".")) return "项目名称不能以句点结尾。";
  const invalid = name.match(/[<>:"/\\|?*]/);
  if (invalid) return `项目名称不能包含字符「${invalid[0]}」。`;
  if ([...name].some(char => char.charCodeAt(0) < 32)) return "项目名称不能包含控制字符。";
  if (/^(con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³]) *(\.|$)/i.test(name))
    return `「${name}」为系统保留名称。`;
  return "";
}
