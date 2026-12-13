import { appendFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { draft, ensure, folder, journal, load, read, submission, validateAction } from './progress/model.mjs'
import { nextActions, pages } from './progress/report.mjs'

process.chdir(fileURLToPath(new URL('../', import.meta.url)))
const git = (...args) => execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] })
const help = `node scripts/progress.mjs [status | show 任务 | check [基线提交] | gate 阶段 | render]
  start 任务 负责人 [目标日]
  note 任务 操作人 "进展与下一步" [新目标日]
  block / resume / reopen 任务 操作人 "原因与处理"
  draft 任务 [被测提交]
  submit 任务 操作人
  accept / reject 任务 复核人 "复核意见"
详见 docs/progress/README.md`

function render(plan, check = false) {
  for (const [file, content] of pages(plan)) {
    if (existsSync(file) && read(file) === content) continue
    ensure(!check, file + ' 与数据不符，请先运行 node scripts/progress.mjs render')
    writeFileSync(file, content)
  }
}

function main([op = 'status', id, by, note, due, ...extra]) {
  if (op === 'help' || op === '--help') return console.log(help)
  const log = read(journal)
  const plan = load(log)
  const { list, tasks } = plan
  if (op === 'status') {
    console.log('P0 已验收 ' + list.filter(t => t.accepted).length + '/' + list.length)
    for (const { t, action } of nextActions(plan)) {
      console.log([t.stage, t.id, t.label, action, t.title, t.owner, t.due, t.history.at(-1)?.note].filter(Boolean).join(' · '))
    }
    return
  }
  if (op === 'render') return render(plan)
  if (op === 'check' || op === 'gate') {
    render(plan, true)
    if (op === 'gate') {
      const group = list.filter(t => t.stage === id)
      ensure(group.length, '请指定 P0.1 至 P0.5')
      const pending = group.filter(t => !t.accepted)
      ensure(!pending.length, id + ' 未通过 ' + pending.map(t => t.id + ' ' + t.label).join('、'))
      return console.log(id + ' 已通过验收')
    }
    if (id) {
      ensure(/^[a-f0-9]{7,40}$/.test(id), '请提供基线 Git 提交号')
      const prior = git('show', id + ':' + journal)
      ensure(log.startsWith(prior), '已记录流水只能追加，请保留基线历史')
    }
    console.log('管理数据校验通过 · ' + list.length + ' 张卡 · ' +
      list.flatMap(t => t.checks).length + ' 项条件 · ' + plan.history.length + ' 条流水。产品验收请另查 gate。')
    return
  }
  const t = tasks.get(id)
  ensure(t, help)
  if (op === 'show') {
    const content = pages(plan).get('docs/progress/' + t.stage + '.md')
    console.log([t.stage, t.label, t.owner, t.due].filter(Boolean).join(' · '))
    if (t.waiting.length) console.log('待前置 ' + t.waiting.join('、'))
    return console.log(id + content.split('## ' + id + '\n')[1].split('\n## ')[0].split('<!--')[0].trimEnd())
  }

  validateAction(t, op)
  const path = folder(t, t.attempt + 1)
  if (op === 'draft') {
    ensure(!note && (!by || /^[a-f0-9]{7,40}$/.test(by)), '可选被测版本为 Git 提交号')
    const commit = git('rev-parse', '--verify', (by || 'HEAD') + '^{commit}').trim()
    mkdirSync(path, { recursive: true })
    const file = path + '/record.json'
    ensure(!existsSync(file), '已有草稿，请继续填写 ' + file)
    writeFileSync(file, JSON.stringify(draft(t, commit), null, 2) + '\n', { flag: 'wx' })
    return console.log('请填写 ' + file + '，确认被测提交 ' + commit + '，将脱敏证据放入同一目录。')
  }

  ensure(by && !extra.length && (!due || op === 'note') && (op !== 'submit' || !note), help)
  const event = { at: new Date().toISOString(), id, op, by }
  if (['start', 'submit', 'accept'].includes(op)) event.requires = t.deps
  if (op === 'start') event.due = note
  else Object.assign(event, { note, due })
  if (op === 'submit') {
    const { digest, record } = submission(t, t.attempt + 1)
    ensure(record.basis === t.basis, '草稿依据已变化，请移走未提交的草稿并重新生成和实测')
    git('cat-file', '-e', record.commit + '^{commit}')
    event.commit = record.commit
    event.digest = digest
  }
  if (op === 'accept') event.digest = t.submitted?.digest
  const line = JSON.stringify(event) + '\n'
  const updated = load(log + line)
  ensure(read(journal) === log, '流水已更新，请重新核对')
  appendFileSync(journal, line)
  render(updated)
  console.log(id + ' · ' + updated.tasks.get(id).label + ' · 已更新 NEXT.md')
}

try {
  main(process.argv.slice(2))
} catch (error) {
  console.error(error.message)
  process.exitCode = 1
}
