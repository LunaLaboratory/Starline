import io
s = io.open('agents/docs/agents-log.md', encoding='utf-8').read()
h = s.find('## 2026/10/15/(utc+9)/05:26/45 [yoin]')
i = s.find('\ufffd')
print('my_section_start=', h, 'fffd_at=', i, 'total=', len(s))
print('inside_my_section=', h != -1 and i > h)
print(repr(s[i - 100:i + 40]))
