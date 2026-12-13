"""Check QH-101 samples with native complex arithmetic, independently of Rust."""
import copy
import json
import platform
from pathlib import Path

if not __debug__:
    raise RuntimeError('Enable Python assertions for review')

observed = json.loads(Path('observed.json').read_text())
examples = Path('checkout/docs/design/examples')
mixed = json.loads((examples / 'mixed-evidence.json').read_text())
readout = json.loads((examples / 'readout-comparison.json').read_text())
print('Independent input comparison on Python', platform.python_version())
assert len(observed) == 8


def check_spec(result, spec, count):
    assert result['count'] == count
    assert result['window'] == [spec['window']['start'], spec['window']['end_exclusive']]
    assert result['requests'] == spec['requested_quantities']
    assert [b['id'] for b in result['batches']] == spec['batch_order'] == ['A', 'B']


for name in ['base', 'reverse_pair', 'bias_missing', 'bias_changed', 'integer_tie']:
    data = copy.deepcopy(mixed['input'])
    if name == 'reverse_pair':
        data['analysis_spec']['requested_quantities'][3]['channels'] = ['R1', 'R2']
    elif name in ('bias_missing', 'bias_changed'):
        data['captures'][1]['conditions']['bias_mv'] = None if name == 'bias_missing' else 135
    elif name == 'integer_tie':
        data['captures'][1]['channels'][1].update(I=[12, 10, 1, 5, 9, 10, 12], Q=[1, 1, 7, 5, 1, 1, 1])
    actual = observed[name]
    check_spec(actual, data['analysis_spec'], 42)
    shared = data['shared_context']
    assert actual['shared'] is True and actual['sideband'] == shared['sideband']
    n = 0
    for c, batch in zip(data['captures'], actual['batches']):
        assert c['capture_id'] == batch['id'] and batch['lo'] == c['lo']['readback_hz']
        assert batch['bias'] == c['conditions']['bias_mv']
        assert len(batch['rows']) == len(c['channels']) == 3
        for channel, row in zip(c['channels'], batch['rows']):
            assert row['id'] == channel['channel_id']
            assert row['devices'] == channel['device_candidates']
            assert row['if'] == shared['axes_hz'][row['id']]
            assert row['valid'] == shared['valid_mask']
            assert row['iq'] == {'I': channel['I'], 'Q': channel['Q'], 'scale': shared['scale']}
            assert len(row['if']) == len(row['iq']['I']) == len(row['iq']['Q']) == 7
            n += len(row['if'])
    assert n == 42
    print(f'{name}: 42/42 integer I/Q pairs, axes, masks, scale, bias and request order match')

g = readout['generator']
for name in ['full', 'missing_lo_value', 'missing_frequency_mapping']:
    actual = observed[name]
    check_spec(actual, readout['analysis_spec'], 966)
    unbound = name == 'missing_frequency_mapping'
    assert actual['shared'] is (None if unbound else True)
    assert actual['sideband'] == (None if unbound else 'upper')
    count = 0
    worst = 0.0
    for batch in actual['batches']:
        cfg = readout['captures'][batch['id']]
        assert batch['lo'] == (None if batch['id'] == 'B' and name != 'full' else cfg['lo_readback_hz'])
        assert [r['id'] for r in batch['rows']] == readout['context']['resonators']
        for row in batch['rows']:
            assert row['valid'] == [True] * 161 and len(row['if']) == len(row['iq']) == 161
            center = cfg['center_if_hz'][row['id']]
            for idx, (re, im) in enumerate(row['iq']):
                freq = g['first_if_hz'][row['id']] + g['step_hz'] * idx
                assert row['if'][idx] == freq
                wanted = 1 - g['depth'] / (1 + 2j * (freq - center) / g['linewidth_hz'])
                diff = abs(complex(re, im) - wanted)
                assert diff < 1e-14, (name, batch['id'], row['id'], idx, diff)
                worst = max(worst, diff)
                count += 1
    assert count == 966
    print(f'{name}: {count}/966 complex samples, axes and metadata match. '
          f'Max complex absolute error = {worst:.6g} (limit 1e-14)')

print('5 x 42 integer pairs and 3 x 966 generated samples passed. No expected results used.')
