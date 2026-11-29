import {strictEqual} from 'node:assert';
import {test} from 'node:test';
import {add, multiply} from './calculator.mjs';

test('AC01 addition', () => strictEqual(add(2, 3), 5));
test('AC02 multiplication', () => strictEqual(multiply(2, 3), 6));
