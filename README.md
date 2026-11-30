# Registro de Ventas en Solana · Proyecto final Advanced

- **Participante:** Rubi Reyes Hernandez
- **Ruta:** Solana Engineering Track · Advanced (WayLearn)
- **Repositorio:** https://github.com/ruuux08/registro-ventas-solana
- **Red:** Devnet
- **Program ID:** `58YjFc4U5cT973RRBbipLTmQmEo5Qu2Xgx3upxvZXNzZ`
- **Programa en Explorer:** https://explorer.solana.com/address/58YjFc4U5cT973RRBbipLTmQmEo5Qu2Xgx3upxvZXNzZ?cluster=devnet

## Descripción

Aplicación para que un negocio lleve el registro de sus **clientes** y **ventas** en Solana. Cada entidad es una cuenta PDA derivada de su padre:

```
registro  <- [b"registro", nombre_negocio, owner]
cliente   <- [b"cliente",  registro, id_cliente]
venta     <- [b"venta",    cliente,  sku]
```

El programa (Rust + Anchor) valida los permisos y la pertenencia; el frontend (React + TypeScript) lee las cuentas, construye las instrucciones con el cliente generado por Codama y pide la firma a la wallet.

> El importe de una venta es un dato del ejercicio: no transfiere SOL ni tokens.

## Tecnologías

Rust · Anchor · Solana Playground · Solana Devnet · TypeScript · React · Vite · Wallet Adapter · Solana Kit · web3.js · Codama

## Baja condicionada de clientes (día 5)

Instrucción `eliminar_cliente(id_cliente)`:

- Solo el owner del registro puede hacerla (`has_one = owner`).
- La restricción `cliente.compras == 0 && cliente.historial.is_empty()` impide eliminar un cliente con ventas activas → error `VentasActivas` (6002).
- Cierra la cuenta del cliente (`close = owner`, el rent vuelve al owner) y la quita de `registro.clientes`, con lo que se libera uno de los 10 lugares.
- `id_counter` no baja: los ids nunca se reutilizan.

## Mejora funcional: renombrar clientes y validar nombres

1. **Nueva instrucción `renombrar_cliente(id_cliente, nuevo_nombre)`**: corrige el nombre de un cliente sin borrarlo ni perder su historial de ventas. No paga rent, porque el espacio de 30 bytes ya está reservado.
2. **Validación del nombre en el programa** (`validar_nombre`), usada por `crear_cliente` y `renombrar_cliente`:
   - recorta los espacios del inicio y del final;
   - rechaza un nombre vacío → `NombreVacio` (6003);
   - rechaza más de 30 bytes UTF-8 → `NombreLargo` (6004).
3. **Frontend**: pestañas nuevas *Renombrar cliente* y *Eliminar cliente*; la UI aplica la misma regla antes de pedir la firma, y los errores nuevos se muestran con su nombre.

Las cuentas `Registro`, `Cliente` y `Venta` no cambian, así que el contrato del IDL del bootcamp se mantiene.

## Estructura

| Ruta | Contenido |
| --- | --- |
| `programa/src/lib.rs` | Programa Anchor desplegado en Playground |
| `programa/tests/registro.test.ts` | Pruebas de Playground de la baja y la mejora |
| `src/` | Frontend React |
| `src/solana/acciones.ts` | Operaciones, incluidas `eliminarCliente` y `renombrarCliente` |
| `clients/js/` | Cliente generado por Codama desde `idl.json` |
| `tests/` | Pruebas automatizadas del frontend (sin transacciones) |
| `scripts/` | Importación del IDL y generación del cliente |
| `idl.json` | IDL exportado del programa desplegado |

## Instalación y ejecución

Requisitos: Node.js 22 y una wallet de navegador (por ejemplo Phantom o Solflare) en **Devnet** con SOL de prueba.

```bash
npm ci
npm run verificar
npm run dev
```

Abrir http://localhost:5173/.

Para conectar otro despliegue: `npm run configurar:idl -- ./idl-nuevo.json --program-id TU_PROGRAM_ID`.

> En Windows, `scripts/generar-cliente.mjs` llama a Codama desde su API en vez de su CLI, porque la CLI falla con las rutas `C:\...`.

## Resultados de las pruebas

### Automatizadas (`npm run verificar`)

13 pruebas OK: las 9 originales y 4 nuevas en `tests/baja-y-mejora.test.ts` (serialización y roles de `eliminar_cliente` y `renombrar_cliente`, validación del nombre y traducción de los errores nuevos). TypeScript y build también OK.

### Playground (`programa/tests/registro.test.ts`)

**9 passing** en Devnet contra el programa desplegado. Las transacciones (todas `finalized`, sin error):

| Prueba | Resultado | Transacción |
| --- | --- | --- |
| Crear registro | ✅ | [4ridpq…xCyp](https://explorer.solana.com/tx/4ridpqhzLUyajXrE1vGZKxV1PEYwCjGTpQSNNdcPc5TasHG2WSeHCViWYku79q3W9bu6cREuJVB5WhKGC8mxPCyp?cluster=devnet) |
| Crear cliente con nombre vacío (mejora) | ✅ Rechazado: `NombreVacio` | — (rechazada en simulación) |
| Crear cliente `"  Ana  "` → guarda `"Ana"` (mejora) | ✅ | [3aLfQQ…1rM5](https://explorer.solana.com/tx/3aLfQQUQukKiPmqsRXBmvJ2GFP9FHca9j3GrrBBtoLnELqNB4XknKjJ2LMos1Ci18475C4Bq2cuggSwmD1ZA1rM5?cluster=devnet) |
| Renombrar cliente a `"Ana Lopez"` (mejora) | ✅ | [4cMwmm…UUNT](https://explorer.solana.com/tx/4cMwmmu37eMmKH7qnhUxzkXBojNNgcxSyEcVKkcHtXBmTd8oK6d69fXTRBELcYciRMf4B1Xcc9JSTkLKQKrRUUNT?cluster=devnet) |
| Renombrar con más de 30 bytes (mejora) | ✅ Rechazado: `NombreLargo` | — (rechazada en simulación) |
| Registrar venta | ✅ | [5YtPNN…sxv](https://explorer.solana.com/tx/5YtPNNv2WATssjfnNbf7rvHdU1LeF5znio8UVDDuZcnRJTikyny1rSxopYHBGeng8JG6x4fRnG1SXY4WeDkU9sxv?cluster=devnet) |
| Eliminar cliente con ventas (día 5) | ✅ Rechazado: `VentasActivas` | — (rechazada en simulación) |
| Devolver venta | ✅ | [5sQMaR…54t2](https://explorer.solana.com/tx/5sQMaRuLVf741tUrLYwaNFAhm273QM4Cv4pSTU8NPu4rTqbw4yS1sGdPoubiDY61nan11Xwwb4tTTa5bJrvi54t2?cluster=devnet) |
| Eliminar cliente sin ventas (día 5) | ✅ Cuenta cerrada | [5QNHRK…dKv](https://explorer.solana.com/tx/5QNHRKWdk8XVYaxSoSLL9xF9FkZHvZNtjjhetsHnrTw1QnLyMbYQ7PqNVmEAChDEq7tNVrnwevH5dSiPJrqCUdKv?cluster=devnet) |

![Pruebas en Playground](evidencias/02-tests-playground.jpg)

### Manuales en Devnet desde el frontend

App local (`npm run dev`) conectada a Devnet, firmando con Phantom (`F8C7A3…cdw8`), negocio `Cafe WayLearn D1`. Segunda ronda con el cliente #2 (el #1 se usó en una primera pasada y se eliminó; los ids no se reutilizan).

| Prueba | Resultado esperado | Resultado | Transacción |
| --- | --- | --- | --- |
| Crear negocio | Registro creado | ✅ | [3FWnYd…zz4A](https://explorer.solana.com/tx/3FWnYd2LDaikFzS5og87fLYq3Pvwbnwebgh4PaNYE2davT5THXYnjukPfgRiFjvFsLHBQJsrzh26aqjimsmPzz4A?cluster=devnet) |
| Crear cliente | Cliente #2 registrado | ✅ | [4U4Tzp…S5yq](https://explorer.solana.com/tx/4U4Tzpv6Pr5ZRn2M7tKb8N9NhwtJLuoSbW6aLoUhBGRDDDSWbPfZByPXttQbnENskebuF1wptjJiUmLweHE2S5yq?cluster=devnet) |
| Registrar venta | Venta guardada | ✅ | [4THkcu…v221](https://explorer.solana.com/tx/4THkcuBeCPkstNzRcJ4gCpTS4E9tCxfAfEGkWyPEe1ut5L5rCrTWJNHPxsUJUaB36PJkXvuDsKu3R8DGqsk1v221?cluster=devnet) |
| Consultar registro | Datos visibles | ✅ (ver captura) | — (lectura sin firma) |
| Modificar importe | 50 → 75 | ✅ | [2X5N5W…DH81q](https://explorer.solana.com/tx/2X5N5WVc6J8wNdLQ6zTj79BkzeBQzAhbZynj1163osYXy8froiSCbwsFT6JxmVmThz6F7gPaZ6tJWmuxCggDH81q?cluster=devnet) |
| Renombrar cliente (mejora) | Ana → Ana Lopez | ✅ | [4ujY1s…MQF4B](https://explorer.solana.com/tx/4ujY1sMecNW9FYmiAguKKbY1uD2MWcZLm2j4apqEk79VXn8oij7V7gKo2VWYpvMCjJo4Yxtd8hZgE8MxnTmMQF4B?cluster=devnet) |
| Eliminar cliente con ventas | Rechazada: `VentasActivas` | ✅ Rechazada en la simulación; no llega a la red | — (ver prueba de Playground) |
| Devolver venta | Venta eliminada | ✅ | [2X1uXU…JHqKY](https://explorer.solana.com/tx/2X1uXUHexMVfFT8bQc6t64TwnxGjRa521kik8SNZBDYW9QWWriRkQEyxUx3vCsJ42PuStLuHkAQE5JgVU4TJHqKY?cluster=devnet) |
| Eliminar cliente sin ventas | Cliente eliminado, cuenta cerrada | ✅ | [L4eE4g…JF9Q](https://explorer.solana.com/tx/L4eE4gi1Lwameqe9ZjNVA9X7u7XZ5SPuisXCzVDhv4RnGQhNKMGYmEsdzq2V5tpCGzWiTHBEZH3fASKmiq5JF9Q?cluster=devnet) |
| Crear cliente con nombre vacío (mejora) | Rechazado | ✅ La UI lo bloquea antes de firmar; el programa también (`NombreVacio`, prueba de Playground) | — |

También se comprobó: conexión de la wallet, solicitud de firma, confirmación en la red y actualización automática de la lista tras cada operación.

## Capturas

### Despliegue en Devnet

![Despliegue en Playground](evidencias/01-deploy.jpg)

### App conectada a Devnet

Cliente #2 renombrado a "Ana Lopez", con su venta corregida a 75:

![App con el registro](evidencias/03-app.png)

## Créditos

Basado en [Registro-Ventas-Solana-PDA](https://github.com/WayLearnLatam/Registro-Ventas-Solana-PDA) y [Registro-Ventas-Solana-App](https://github.com/WayLearnLatam/Registro-Ventas-Solana-App) de WayLearn. Proyecto educativo solo para Devnet.
