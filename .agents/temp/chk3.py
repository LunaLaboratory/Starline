import io
s = io.open('agents/docs/agents-log.md', encoding='utf-8').read()
print('fffd=', s.count(chr(0xfffd)), 'pct_yd=', s.count('%yd'), 'utc_head=', s.count('## 2026/10/14/(utc)/20/26/45 [yoin](v5)'))
s2 = io.open('agents/docs/cmdlog.md', encoding='utf-8').read()
print('cmdlog fffd=', s2.count(chr(0xfffd)), 'yoin=', s2.count('yoin'))
s3 = io.open('agents/list/yoin.md', encoding='utf-8').read()
print('intro fffd=', s3.count(chr(0xfffd)), 'lines=', s3.count(chr(10)))
