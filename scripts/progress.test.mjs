import test from 'node:test'
import assert from 'node:assert/strict'
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))
const plan = 'docs/progress/plan.json'
const log = 'docs/progress/events.jsonl'

// Run the actual CLI against an empty, disposable history, never the development log.
function project(t) {
  const cwd = mkdtempSync(join(tmpdir(), 'quantum-plan-'))
  t.after(() => rmSync(cwd, { recursive: true, force: true }))
  mkdirSync(join(cwd, 'docs/progress'), { recursive: true })
  for (const file of ['scripts/progress.mjs', 'scripts/progress', 'docs/design', plan]) {
    cpSync(join(root, file), join(cwd, file), { recursive: true })
  }
  const read = file => readFileSync(join(cwd, file), 'utf8')
  const write = (file, text) => writeFileSync(join(cwd, file), text)
  write(log, '')
  function execute(program, args, status = 0) {
    const env = { PATH: process.env.PATH, HOME: cwd, TMPDIR: tmpdir(), GIT_CONFIG_NOSYSTEM: '1' }
    const res = spawnSync(program, args, { cwd, encoding: 'utf8', env })
    assert.equal(res.status, status, [program, ...args, res.error, res.stdout, res.stderr].join(' '))
    return status === 0 ? res.stdout : res.stderr
  }
  const git = (...args) => execute('git', ['-c', 'core.hooksPath=/dev/null', ...args]).trim()
  git('init', '--quiet')
  function commit() {
    git('add', log)
    git('-c', 'user.name=Example', '-c', 'user.email=test@example.invalid', 'commit', '--no-gpg-sign', '-qm', 'test')
    return git('rev-parse', 'HEAD')
  }
  const head = commit()
  const run = (...args) => execute(process.execPath, ['scripts/progress.mjs', ...args])
  const fail = (...args) => execute(process.execPath, ['scripts/progress.mjs', ...args], 1)
  run('render')
  function prepare(id, { build = 'test-1', result = 'pass' } = {}) {
    const output = run('draft', id, head)
    const file = output.match(/docs\/progress\/evidence\/[^ ]+\/record.json/)[0]
    const proof = file.replace('record.json', 'output.txt')
    const r = JSON.parse(read(file))
    if (r.counts) for (const key of Object.keys(r.counts)) r.counts[key] = 0
    Object.assign(r, { build, environment: 'isolated', inputs: 'synthetic', load: 'one', cache: 'off',
      steps: 'test harness', deviations: result === 'pass' ? 'none' : 'mismatch' })
    for (const c of r.checks) Object.assign(c, { actual: 'test fixture', result, evidence: 'output.txt' })
    write(file, JSON.stringify(r))
    write(proof, 'mock output')
    return { file, proof, r }
  }
  function complete(id, options) {
    run('start', id, 'dev')
    prepare(id, options)
    run('submit', id, 'dev')
    run('accept', id, 'reviewer', 'compared')
  }
  return { read, write, run, fail, prepare, complete, commit }
}

test('验收计数、前置阶段、阻塞与流水只追加', t => {
  const { read, write, run, fail, commit } = project(t)
  assert.match(run('check'), /管理数据校验通过/)
  assert.match(run('status'), /QH-101 · 可开工/)
  assert.match(fail('gate', 'P0.1'), /未通过/)
  assert.match(fail('start', 'QH-102', 'dev'), /前置未验收/)
  assert.match(fail('start', 'QH-201', 'dev'), /前置未验收/)
  assert.match(fail('start', 'QH-101', 'dev', '2026-02-30'), /目标日/)
  assert.equal(read(log), '')
  run('start', 'QH-101', 'dev', '2026-12-20')
  run('note', 'QH-101', 'dev', 'first step', '2026-12-21')
  run('block', 'QH-101', 'dev', 'awaiting toolchain')
  const base = commit()
  assert.match(run('status'), /阻塞.*2026-12-21.*awaiting toolchain/)
  fail('draft', 'QH-101')
  run('resume', 'QH-101', 'dev', 'toolchain ready')
  run('check', base)
  write(log, read(log).replace('first step', 'changed'))
  run('render')
  assert.match(fail('check', base), /只能追加/)
})

test('缺证、伪造条件、失败退回、重验与证据被改动', t => {
  const { read, write, run, fail, prepare } = project(t)
  const id = 'QH-101'
  run('start', id, 'dev')
  fail('accept', id, 'reviewer', 'missing evidence')
  const { file, r, proof } = prepare(id, { result: 'fail' })
  fail('draft', id)
  const submit = () => fail('submit', id, 'dev')
  write(proof, '')
  assert.match(submit(), /非空/)
  write(proof, 'mock output')
  write(file, JSON.stringify({ ...r, build: '' }))
  assert.match(submit(), /build/)
  write(file, JSON.stringify({ ...r, checks: r.checks.slice(1) }))
  assert.match(submit(), /条件不匹配/)
  write(file, JSON.stringify(r))
  run('submit', id, 'dev')
  assert.match(fail('accept', id, 'reviewer', 'ignore'), /失败项/)
  run('reject', id, 'reviewer', 'mismatch')
  prepare(id)
  run('submit', id, 'dev')
  assert.match(run('status'), /0\/30/)
  run('accept', id, 'reviewer', 'retested')
  assert.match(run('status'), /1\/30/)
  assert.match(read('docs/progress/P0.1.md'), /QH-101-01.*\n.*退回.*\n.*QH-101-02/)
  run('check')
  write(proof, 'changed')
  assert.match(fail('check'), /证据被修改/)
})

test('设计和样例变更后，已验收与待验收的卡都需复验', t => {
  const { read, write, run, fail, complete, prepare } = project(t)
  complete('QH-101')
  run('start', 'QH-102', 'dev')
  prepare('QH-102')
  run('submit', 'QH-102', 'dev')
  const file = 'docs/design/examples/mixed-evidence.json'
  write(file, read(file) + '\n')
  assert.match(fail('check'), /render/)
  run('render')
  assert.match(read('NEXT.md'), /已验收 0\/30.*待复验 2/)
  fail('accept', 'QH-102', 'reviewer', 'old case')
  run('reject', 'QH-102', 'reviewer', 'outdated')
  run('reopen', 'QH-101', 'dev', 'new fixture')
  prepare('QH-101')
  run('submit', 'QH-101', 'dev')
  run('accept', 'QH-101', 'reviewer', 'new case')
  assert.match(run('status'), /QH-102 · 开发中/)
})

test('禁止环、缺失的联审和手改的看板', t => {
  const { read, write, fail } = project(t)
  write('NEXT.md', '100%')
  assert.match(fail('check'), /NEXT.md/)
  const stages = JSON.parse(read(plan))
  stages[0].tasks[0].needs.push('QH-102')
  write(plan, JSON.stringify(stages))
  assert.match(fail('check'), /前置任务/)
  stages[0].tasks[0].needs = []
  stages[4].tasks[0].reviews.pop()
  write(plan, JSON.stringify(stages))
  assert.match(fail('check'), /D-07/)
})

test('新增的前置条件不改写历史，卡片暂停计入进度', t => {
  const { read, write, run, fail, complete } = project(t)
  complete('QH-101')
  complete('QH-103')
  const old = read(log)
  const stages = JSON.parse(read(plan))
  stages[0].tasks.find(task => task.id === 'QH-103').needs.push('QH-102')
  write(plan, JSON.stringify(stages))
  run('render')
  run('check')
  assert.match(run('show', 'QH-103'), /待复验.*\n待前置 QH-102/)
  assert.equal(read(log), old)
  run('reopen', 'QH-103', 'dev', 'new dependency')
  assert.match(fail('draft', 'QH-103'), /前置未验收/)
})

test('依序走完五阶段，混用构建无法放行，重开会撤回下游通过状态', t => {
  const { read, write, run, fail, complete, prepare } = project(t)
  for (const stage of JSON.parse(read(plan))) {
    for (const { id } of stage.tasks) {
      if (id === 'QH-505') break
      complete(id)
    }
    if (stage.id !== 'P0.5') run('gate', stage.id)
  }
  run('start', 'QH-505', 'dev')
  const { file, r } = prepare('QH-505', { build: 'other' })
  assert.match(fail('submit', 'QH-505', 'dev'), /同一提交和构建/)
  r.build = 'test-1'
  r.counts.设备访问 = null
  write(file, JSON.stringify(r))
  assert.match(fail('submit', 'QH-505', 'dev'), /请填写实测次数/)
  r.counts.设备访问 = 1
  write(file, JSON.stringify(r))
  run('submit', 'QH-505', 'dev')
  assert.match(fail('accept', 'QH-505', 'reviewer', 'passed'), /禁止放行 设备访问/)
  run('reject', 'QH-505', 'reviewer', 'incorrect counts')
  prepare('QH-505')
  run('submit', 'QH-505', 'dev')
  fail('gate', 'P0.5')
  run('accept', 'QH-505', 'reviewer', 'passed')
  run('gate', 'P0.5')
  assert.match(run('status'), /30\/30/)
  run('reopen', 'QH-104', 'dev', 'regression')
  assert.match(fail('gate', 'P0.1'), /QH-105 待复验/)
  assert.match(fail('gate', 'P0.5'), /QH-505 待复验/)
  run('check')
})
