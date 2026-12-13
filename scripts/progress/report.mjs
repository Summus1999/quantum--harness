import { dir, folder } from './model.mjs'

const generated = '<!-- 由 node scripts/progress.mjs render 生成。任务改 plan.json，状态用命令更新。 -->'
const navigation = '[总看板](../../NEXT.md) · [工作方法](README.md) · [架构追溯](trace.md) · [放行条件](../design/08-deployment-and-release.md)'
const join = items => items.join('、') || '—'
const cell = str => String(str || '—').replaceAll('|', '&#124;').replaceAll('<', '&lt;').replace(/[\r\n]+/g, ' ')
const link = (text, url) => '[' + text + '](' + url + ')'
const card = (t, prefix = '') => link(t.id, prefix + t.stage + '.md#' + t.id.toLowerCase())
const count = ts => ts.filter(t => t.accepted).length + '/' + ts.length
const last = t => t.history.at(-1)
const actions = { start: '开工', note: '进展', block: '阻塞', resume: '恢复', submit: '提验', reject: '退回', accept: '验收通过', reopen: '重开' }
const when = at => at.slice(0, 16).replace('T', ' ') + ' UTC'
const footer = lines => [...lines, '', generated, ''].join('\n')

export function nextActions({ list }) {
  return list.filter(t => !t.accepted && !t.waiting.length).map(t => {
    const action = t.stale ? (t.state === 'review' ? '退回后复验' : '重开后复验') :
      { open: '领取', active: '继续开发', blocked: '解除阻塞', review: '复核证据' }[t.state]
    return { t, action }
  })
}

function dashboard(plan) {
  const { stages, list, history } = plan
  const current = list.find(t => !t.accepted)
  const nav = '[开发与验收说明](docs/progress/README.md) · [按规则、模块和样例查任务](docs/progress/trace.md) · [实施范围](docs/design/08-deployment-and-release.md) · [变更流水](docs/progress/events.jsonl)'
  const lines = ['# Quantum Harness · 开发看板', '', nav, '',
    '**P0 已验收 ' + count(list) + '**　开发中 ' + list.filter(t => t.state === 'active').length + '　待验收 ' + list.filter(t => t.label === '待验收').length +
      '　阻塞 ' + list.filter(t => t.state === 'blocked').length + '　待复验 ' + list.filter(t => t.stale).length,
    '', '进度只计当前有效、已复核的任务卡。卡片大小不一，比例不代表剩余工时。设计样例只提供预期。', '']
  if (current) {
    lines.push('## 下一步', '', '| 操作 | 任务 | 负责人 | 目标日 | 最近记录 |', '| --- | --- | --- | --- | --- |')
    for (const { t, action } of nextActions(plan)) {
      lines.push('| ' + [action, card(t, dir + '/') + ' ' + t.title, cell(t.owner), cell(t.due), cell(last(t)?.note)].join(' | ') + ' |')
    }
    const focus = nextActions(plan)[0].t
    lines.push('', '**' + focus.id + ' 交付物**　' + focus.deliver, '', '**验收证据**　' + focus.proof,
      '', '运行 `node scripts/progress.mjs show ' + focus.id + '` 查看条件与历史。' +
        (focus.ready ? '领取时运行 `node scripts/progress.mjs start ' + focus.id + ' 你的名字`。' : ''))
  } else {
    lines.push('**P0 联合验收已通过。** 按照[下一阶段准入清单](docs/design/08-deployment-and-release.md)准备 P1。')
  }
  lines.push('', '## 五个里程碑', '', '按序推进。每一行都可打开任务、依赖和逐项验收记录。', '',
    '| 阶段 | 已验收 | 状态 | 通过条件 |', '| --- | --- | --- | --- |')
  for (const s of stages) {
    const group = list.filter(t => t.stage === s.id)
    const state = group.every(t => t.accepted) ? '通过' : s.id === current?.stage ? '当前' : '待前置'
    lines.push('| ' + [link(s.id + ' ' + s.title, dir + '/' + s.id + '.md'), count(group), state, s.goal].join(' | ') + ' |')
  }
  lines.push('', '## 最近变更', '')
  if (!history.length) lines.push('尚未领取任务，暂无实现验收记录。')
  else {
    lines.push('| 时间 | 任务 | 操作人 | 动作 | 说明 |', '| --- | --- | --- | --- | --- |')
    for (const e of history.slice(-8).reverse()) {
      lines.push('| ' + [when(e.at), card(plan.tasks.get(e.id), dir + '/'), cell(e.by), actions[e.op], cell(e.note || e.due)].join(' | ') + ' |')
    }
  }
  lines.push('', '## 放行底线', '',
    '旧代覆盖、跨缺口确认、未经授权外写、访问设备、无证据的正式数值，任一出现都要退回。' +
    '真实模型、外部脚本和设备控制不进入 P0。后续范围见[路线与待决项](docs/progress/README.md#后续阶段)。')
  return footer(lines)
}

function stagePage(s, plan) {
  const ts = plan.list.filter(t => t.stage === s.id)
  const lines = ['# ' + s.id + ' · ' + s.title, '', navigation, '', '**已验收 ' + count(ts) + '**　' + s.goal, '',
    '表中列出阶段内的直接前置。' + (s.id === 'P0.1' ? '先从没有前置的卡片开始。' : '上一阶段全部验收后可开工。'),
    '', '| 编号 | 交付任务 | 直接前置 | 状态 | 负责人 | 目标日 |', '| --- | --- | --- | --- | --- | --- |']
  for (const t of ts) {
    lines.push('| ' + [card(t), t.title, join(t.needs), t.label, cell(t.owner), cell(t.due)].join(' | ') + ' |')
  }
  for (const t of ts) {
    const links = [
      ...t.modules.map(m => link(m, '../design/modules/' + m + '.md')),
      ...t.rules.map(r => link(r, '../design/' + plan.rules.get(r))),
      ...t.reviews.map(d => link(d, '../design/v0.5-review.md'))
    ]
    lines.push('', '## ' + t.id, '', '**' + t.title + '**　' + t.deliver, '',
      '设计依据　' + links.join(' · '), '',
      '测试输入　' + t.examples.map(e => link(e, '../design/examples/' + e + '.json')).join(' · '), '',
      ...t.checks.map((c, i) => (i + 1) + '. ' + c), '', '**留存证据**　' + t.proof)
    if (t.stale) lines.push('', '> 依据或前置验收已变动。旧记录保留，须重新提验。')
    if (t.history.length) {
      lines.push('', '| 时间 | 操作人 | 动作 | 说明或证据 |', '| --- | --- | --- | --- |')
      let n = 0
      for (const e of t.history) {
        const detail = e.op === 'submit' ? link('第 ' + (++n) + ' 次验收 · ' + e.commit.slice(0, 10), folder(t, n).slice(dir.length + 1) + '/record.json') :
          cell([e.note, e.due].filter(Boolean).join(' · '))
        lines.push('| ' + [when(e.at), cell(e.by), actions[e.op], detail].join(' | ') + ' |')
      }
    }
  }
  return footer(lines)
}

function trace({ list, rules, reviews }) {
  const lines = ['# 从架构追到开发和验收', '', navigation, '',
    '点击任务编号查看验收条件和历次证据。覆盖表示已安排任务，是否通过以有效验收记录为准。', '',
    '## 七项联审', '', '每个反例先在对应环节核对，最后在同一候选构建上重跑。', '',
    '| [反例](../design/v0.5-review.md) | 开发任务 | 联合验收 | 已验收卡数 |', '| --- | --- | --- | --- |']
  const links = ts => join(ts.map(t => card(t)))
  for (const [d, title] of reviews) {
    const ts = list.filter(t => t.reviews.includes(d))
    lines.push('| ' + [d + ' ' + title, links(ts.filter(t => t.stage !== 'P0.5')), links(ts.filter(t => t.stage === 'P0.5')), count(ts)].join(' | ') + ' |')
  }
  const sections = [
    ['规则', 'rules', [...rules.keys()], key => rules.get(key)],
    ['模块', 'modules', null, key => 'modules/' + key + '.md'],
    ['样例', 'examples', null, key => 'examples/' + key + '.json']
  ]
  for (const [title, field, keys, path] of sections) {
    lines.push('', '## ' + title, '', '| ' + title + ' | 关联任务 | 已验收卡数 |', '| --- | --- | --- |')
    for (const key of keys || [...new Set(list.flatMap(t => t[field]))].sort()) {
      const ts = list.filter(t => t[field].includes(key))
      lines.push('| ' + [link(key, '../design/' + path(key)), links(ts), count(ts)].join(' | ') + ' |')
    }
    if (field === 'modules') lines.push('',
      '[M08.5 校准依赖](../design/modules/M08.5.md)和 [M08.6 长期记忆](../design/modules/M08.6.md)纳入 P2。M06-sandbox 是 M06 的内部设计。')
  }
  return footer(lines)
}

export function pages(plan) {
  return new Map([['NEXT.md', dashboard(plan)], [dir + '/trace.md', trace(plan)],
    ...plan.stages.map(s => [dir + '/' + s.id + '.md', stagePage(s, plan)])])
}
