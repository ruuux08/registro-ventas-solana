import '../src/polyfills';
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { PublicKey } from '@solana/web3.js';
import { address, createNoopSigner } from '@solana/kit';
import {
  getEliminarClienteInstruction, getEliminarClienteInstructionDataDecoder,
  getRenombrarClienteInstruction, getRenombrarClienteInstructionDataDecoder,
} from '../clients/js/src/generated';
import { pdaRegistro, pdaCliente } from '../src/solana/pdas';
import { aWeb3, traducir } from '../src/solana/tx';
import { nombreValido } from '../src/solana/validaciones';

// Direccion publica de fixture. No se crean wallets ni se envian transacciones.
const owner = address(new PublicKey(new Uint8Array(32).fill(7)).toBase58());
const discriminador = (nombre: string) => createHash('sha256').update('global:' + nombre).digest().subarray(0, 8);
const roles = (ix: ReturnType<typeof aWeb3>) => ix.keys.map((cuenta) => [cuenta.isSigner, cuenta.isWritable]);

test('Dia 5: eliminar_cliente serializa el id y marca owner, registro y cliente como escribibles', () => {
  const registro = pdaRegistro('Cafe', owner), cliente = pdaCliente(registro, 3);
  const ix = getEliminarClienteInstruction({ owner: createNoopSigner(owner), registro, cliente, idCliente: 3 });
  assert.deepEqual(Buffer.from(ix.data.subarray(0, 8)), discriminador('eliminar_cliente'));
  assert.equal(getEliminarClienteInstructionDataDecoder().decode(ix.data).idCliente, 3);
  const web3 = aWeb3(ix);
  // owner recibe el rent (mut), registro pierde la PDA de su vector (mut), cliente se cierra (mut)
  assert.deepEqual(roles(web3), [[true, true], [false, true], [false, true]]);
  assert.deepEqual(web3.keys.map((k) => k.pubkey.toBase58()), [owner, registro, cliente]);
});

test('Mejora: renombrar_cliente serializa id y nuevo nombre; el owner firma sin pagar', () => {
  const registro = pdaRegistro('Cafe', owner), cliente = pdaCliente(registro, 1);
  const ix = getRenombrarClienteInstruction({ owner: createNoopSigner(owner), registro, cliente, idCliente: 1, nuevoNombre: 'Ana Lopez' });
  assert.deepEqual(Buffer.from(ix.data.subarray(0, 8)), discriminador('renombrar_cliente'));
  const datos = getRenombrarClienteInstructionDataDecoder().decode(ix.data);
  assert.equal(datos.idCliente, 1);
  assert.equal(datos.nuevoNombre, 'Ana Lopez');
  assert.deepEqual(roles(aWeb3(ix)), [[true, false], [false, false], [false, true]]);
});

test('Mejora: la UI aplica la misma regla de nombre que el programa', () => {
  assert.equal(nombreValido('  Ana Lopez  '), 'Ana Lopez');
  assert.throws(() => nombreValido('   '), /obligatorio/);
  assert.throws(() => nombreValido('X'.repeat(31)), /30 bytes/);
  assert.equal(nombreValido('X'.repeat(30)), 'X'.repeat(30));
});

test('los errores nuevos del programa se traducen con su nombre', () => {
  assert.match(traducir(new Error('custom program error: 0x1772')), /VentasActivas/);
  assert.match(traducir(new Error('custom program error: 0x1773')), /NombreVacio/);
  assert.match(traducir(new Error('custom program error: 0x1774')), /NombreLargo/);
});
