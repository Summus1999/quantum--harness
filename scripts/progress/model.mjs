import { createHash } from 'node:crypto'
import { readFileSync, lstatSync, realpathSync } from 'node:fs'
import { resolve } from 'node:path'

export const dir = 'docs/progress'
export const journal = dir + '/events.jsonl'
export const read = file => readFileSync(file, 'utf8')
const hash = data => createHash('sha256').update(data).digest('hex')
export function ensure(ok, message) {
  if (!ok) throw new Error(message)
}

function filled(value) {
  return typeof value === 'string' && !!value.trim() &&
    !/^(todo|tbd|待填|待补|待确认|\.\.\.|…|-)$/i.test(value.trim())
}

// Use the existing rule and review tables as the source of IDs and links.
export function loadPlan() {
  const stages = JSON.parse(read(dir + '/plan.json'))
  const design = 'docs/design/'
  const boundaries = read(design + 'engineering-boundaries.md')
  const review = read(design + 'v0.5-review.md')
  const rules = new Map(Array.from(boundaries.matchAll(/^\| ([A-Z]+-01) \| \[.+?\]\(([^)]+)\)/gm), m => [m[1], m[2]]))
  const reviews = new Map(Array.from(review.matchAll(/^\| (D-\d+) · ([^|]+) \|/gm), m => [m[1], m[2]]))
  const modules = Array.from(read(design + 'modules/README.md').matchAll(/\]\((M\d+(?:\.\d+)?(?:-sandbox)?)\.md\)/g), m => m[1])
  const deferred = ['M08.5', 'M08.6']
  const tasks = new Map()
  const sources = new Map()
  function digest(path) {
    if (!sources.has(path)) {
      const text = read(design + path)
      if (path.endsWith('.json')) JSON.parse(text)
      sources.set(path, hash(text))
    }
    return sources.get(path)
  }
  ensure(stages.length === 5 && rules.size === 11 && reviews.size === 7, '请核对 v0.5 阶段、工程规则及联审表')
  for (const [i, stage] of stages.entries()) {
    ensure(stage.id === 'P0.' + (i + 1) && stage.tasks.length && filled(stage.goal) && filled(stage.title), '阶段缺失或顺序错误')
    for (const card of stage.tasks) {
      const id = card.id
      ensure(/^QH-[1-5]\d\d$/.test(id) && id[3] === String(i + 1) && !tasks.has(id), '编号重复或阶段不匹配 ' + id)
      for (const field of ['title', 'deliver', 'proof']) ensure(filled(card[field]), id + ' 缺少 ' + field)
      for (const field of ['needs', 'modules', 'rules', 'examples', 'reviews', 'checks']) {
        const values = card[field]
        ensure(Array.isArray(values) && values.every(filled) && new Set(values).size === values.length &&
          (values.length || ['needs', 'reviews'].includes(field)), id + ' 清单无效 ' + field)
      }
      for (const dep of card.needs) ensure(tasks.get(dep)?.stage === stage.id, id + ' 前置任务须在本阶段排在前面 ' + dep)
      for (const m of card.modules) ensure(modules.includes(m) && !deferred.includes(m), id + ' 模块不在 P0 ' + m)
      for (const r of card.rules) ensure(rules.has(r), id + ' 未知规则 ' + r)
      for (const d of card.reviews) ensure(reviews.has(d), id + ' 未知反例 ' + d)
      const refs = ['engineering-boundaries.md', '08-deployment-and-release.md',
        ...card.modules.map(m => 'modules/' + m + '.md'), ...card.rules.map(r => rules.get(r)),
        ...card.examples.map(e => 'examples/' + e + '.json'), ...(card.reviews.length ? ['v0.5-review.md'] : [])]
      const spec = hash(JSON.stringify([card, stage.goal, refs.map(digest)]))
      const deps = [...(stages[i - 1]?.tasks.map(t => t.id) ?? []), ...card.needs]
      tasks.set(id, { ...card, stage: stage.id, spec, deps, state: 'open', attempt: 0, history: [] })
    }
  }
  const list = [...tasks.values()]
  const coverage = (key, values) => {
    for (const value of values) ensure(list.some(t => t[key].includes(value)), '计划未覆盖 ' + value)
  }
  coverage('rules', rules.keys())
  coverage('modules', modules.filter(m => !deferred.includes(m)))
  for (const d of reviews.keys()) {
    ensure(list.some(t => t.stage !== 'P0.5' && t.reviews.includes(d)) &&
      tasks.get('QH-501')?.checks.some(c => c.startsWith(d + ' ')) && tasks.get('QH-501').reviews.includes(d), '缺少实现或联审 ' + d)
  }
  ensure(stages.at(-1).tasks.at(-1).id === 'QH-505' &&
    stages.at(-1).tasks.slice(0, -1).every(t => tasks.get('QH-505').needs.includes(t.id)), '放行卡必须依赖全部联合验收任务')
  return { stages, tasks, list, rules, reviews }
}

export const folder = (task, attempt) => dir + '/evidence/' + task.id + '-' + String(attempt).padStart(2, '0')
const vetoes = ['旧代覆盖', '跨缺口确认', '未经授权外写', '设备访问', '无证据的正式数值', '真实模型调用', '外部脚本执行']

export function draft(task, commit) {
  return {
    task: task.id, attempt: task.attempt + 1, basis: task.basis, commit, build: '', environment: '', inputs: '',
    load: '', cache: '', steps: '', deviations: '',
    ...(task.id === 'QH-505' ? { counts: Object.fromEntries(vetoes.map(key => [key, null])) } : {}),
    checks: task.checks.map(expected => ({ expected, actual: '', result: '', evidence: '' }))
  }
}

// Keep a fingerprint of the submitted record and all referenced local files.
// Earlier attempts stay verifiable even when a later plan changes the checks.
export function submission(task, attempt) {
  const path = folder(task, attempt)
  const file = path + '/record.json'
  ensure(realpathSync(file) === resolve(file) && lstatSync(file).isFile(), '验收记录须为普通文件 ' + file)
  const raw = read(file)
  const record = JSON.parse(raw)
  ensure(record.task === task.id && record.attempt === attempt && /^[a-f0-9]{64}$/.test(record.basis) &&
    /^[a-f0-9]{40}$/.test(record.commit), '核对任务、次数、依据和完整 Git 提交号 ' + file)
  for (const key of ['build', 'environment', 'inputs', 'load', 'cache', 'steps', 'deviations']) {
    ensure(filled(record[key]), file + ' 请填写 ' + key)
  }
  if (task.id === 'QH-505') {
    for (const key of vetoes) {
      const value = record.counts?.[key]
      ensure(Number.isSafeInteger(value) && value >= 0, '请填写实测次数 ' + key)
    }
  }
  const proofs = new Map()
  ensure(Array.isArray(record.checks) && record.checks.length, '无验收项 ' + file)
  for (const [i, c] of record.checks.entries()) {
    const label = task.id + ' 第 ' + (i + 1) + ' 项'
    ensure(filled(c.expected) && filled(c.actual) && ['pass', 'fail'].includes(c.result), label + ' 需要预期、实测和 pass / fail')
    ensure(filled(c.evidence) && !/[/\\\x00-\x1f]/.test(c.evidence) &&
      !['.', '..', 'record.json'].includes(c.evidence), label + ' 需填写本次目录中的证据文件名')
    if (!proofs.has(c.evidence)) {
      const proof = path + '/' + c.evidence
      const stat = lstatSync(proof)
      ensure(stat.isFile() && stat.size && realpathSync(proof) === resolve(proof), label + ' 证据须为非空普通文件')
      proofs.set(c.evidence, hash(readFileSync(proof)))
    }
  }
  return { file, record, digest: hash(JSON.stringify([hash(raw), ...proofs])) }
}

const transitions = {
  start:  { open: 'active' },
  note:   { active: 'active' },
  block:  { active: 'blocked' },
  resume: { blocked: 'active' },
  submit: { active: 'review' },
  accept: { review: 'accepted' },
  reject: { review: 'active' },
  reopen: { accepted: 'active' }
}

function apply(tasks, event) {
  const { op, by, id, at, note, due } = event
  const t = tasks.get(id)
  ensure(t && Object.hasOwn(transitions, op) && transitions[op][t.state], id + ' 状态不允许 ' + op)
  ensure(filled(by) && !/[\r\n]/.test(by) && new Date(at).toISOString() === at, '缺少有效操作人或时间 ' + id)
  if (!['start', 'submit'].includes(op)) ensure(filled(note), op + ' 需要写明原因或复核意见')
  if (due != null) {
    ensure(['start', 'note'].includes(op) && /^\d{4}-\d\d-\d\d$/.test(due) &&
      new Date(due).toISOString().slice(0, 10) === due, '目标日请用 YYYY-MM-DD')
    t.due = due
  }
  if (['start', 'submit', 'accept'].includes(op)) {
    // Check the dependencies in force at the time, not a later revision of the plan.
    ensure(Array.isArray(event.requires), id + ' 缺少当时的前置任务清单')
    const missing = event.requires.filter(dep => tasks.get(dep)?.state !== 'accepted')
    ensure(!missing.length, id + ' 前置未验收 ' + missing.join('、'))
  }
  if (op === 'start') t.owner = by
  if (op === 'submit') {
    const s = submission(t, ++t.attempt)
    ensure(event.digest === s.digest && event.commit === s.record.commit, '已提交的记录或证据被修改 ' + s.file)
    t.submitted = s
  }
  if (op === 'accept') {
    ensure(t.submitted.record.checks.every(c => c.result === 'pass'), '有失败项，请退回并保留本次结果')
    if (id === 'QH-505') {
      const violations = vetoes.filter(key => t.submitted.record.counts[key] !== 0)
      ensure(!violations.length, '禁止放行 ' + violations.join('、'))
    }
    ensure(event.digest === t.submitted.digest, '复核未绑定本次证据')
  }
  t.history.push(event)
  t.state = transitions[op][t.state]
}

export function load(events = read(journal)) {
  const plan = loadPlan()
  const { tasks, list } = plan
  const history = events.trim() ? events.trimEnd().split('\n').map(line => JSON.parse(line)) : []
  for (const event of history) apply(tasks, event)
  // The list is topologically ordered. A changed dependency invalidates its consumers.
  for (const t of list) {
    const deps = t.deps.map(id => tasks.get(id))
    t.waiting = deps.filter(d => !d.accepted).map(d => d.id)
    t.basis = hash(JSON.stringify([t.spec, ...deps.map(d => [d.id, d.submitted?.digest])]))
    const r = t.submitted?.record
    t.stale = ['review', 'accepted'].includes(t.state) && (t.waiting.length > 0 || r.basis !== t.basis)
    t.accepted = t.state === 'accepted' && !t.stale
    t.ready = t.state === 'open' && !t.waiting.length
    t.label = t.stale ? '待复验' : t.ready ? '可开工' :
      { open: '待前置', active: '开发中', blocked: '阻塞', review: '待验收', accepted: '已验收' }[t.state]
    if (r && ['review', 'accepted'].includes(t.state) && !t.stale) {
      ensure(JSON.stringify(r.checks.map(c => c.expected)) === JSON.stringify(t.checks), '验收条件不匹配 ' + t.id)
      if (t.id === 'QH-505') {
        ensure(t.needs.every(id => {
          const other = tasks.get(id).submitted.record
          return r.commit === other.commit && r.build === other.build
        }), '联合验收需使用同一提交和构建，请重开不一致的任务')
      }
    }
  }
  return { ...plan, history }
}

export function validateAction(t, op) {
  ensure(t && (Object.hasOwn(transitions, op) || op === 'draft'), '请核对任务编号或命令')
  if (['start', 'draft', 'submit', 'accept'].includes(op)) {
    ensure(!t.waiting.length, '前置未验收 ' + t.waiting.join('、'))
  }
  if (op === 'draft' || op === 'submit') ensure(t.state === 'active', '请先开始、恢复或重开任务')
  if (op === 'accept') ensure(!t.stale, '依据已变化，请退回并复验')
}
