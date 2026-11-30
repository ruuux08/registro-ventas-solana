# Registro de Ventas en Solana · Proyecto final Advanced

> ✏️ Rellena todo lo que aparece como `TODO` antes de entregar.

- **Participante:** TODO tu nombre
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

TODO: pega la salida del botón **Test** o una captura en `evidencias/`.

### Manuales en Devnet desde el frontend

| Prueba | Resultado esperado | Resultado | Transacción |
| --- | --- | --- | --- |
| Crear negocio | Registro creado | TODO | [tx](TODO) |
| Crear cliente | Cliente registrado | TODO | [tx](TODO) |
| Registrar venta | Venta guardada | TODO | [tx](TODO) |
| Consultar registro | Datos visibles | TODO | — (lectura) |
| Modificar importe | Venta actualizada | TODO | [tx](TODO) |
| Eliminar cliente con ventas | Rechazada: `VentasActivas` | TODO | [tx fallida](TODO) |
| Devolver venta | Venta eliminada | TODO | [tx](TODO) |
| Eliminar cliente sin ventas | Cliente eliminado | TODO | [tx](TODO) |
| Renombrar cliente (mejora) | Nombre actualizado | TODO | [tx](TODO) |
| Crear cliente con nombre vacío (mejora) | Rechazado | TODO | — |

## Capturas

TODO: guarda las capturas en `evidencias/` y enlázalas aquí, por ejemplo:

```md
![Despliegue en Playground](evidencias/01-deploy.png)
![App con el registro](evidencias/02-app.png)
```

## Créditos

Basado en [Registro-Ventas-Solana-PDA](https://github.com/WayLearnLatam/Registro-Ventas-Solana-PDA) y [Registro-Ventas-Solana-App](https://github.com/WayLearnLatam/Registro-Ventas-Solana-App) de WayLearn. Proyecto educativo solo para Devnet.
