# Programa `registro` (Anchor · Solana Playground)

Basado en el programa de WayLearn [Registro-Ventas-Solana-PDA](https://github.com/WayLearnLatam/Registro-Ventas-Solana-PDA), con dos cambios:

| Instrucción | Qué hace |
| --- | --- |
| `eliminar_cliente(id_cliente)` | **Día 5 · baja condicionada.** Cierra la cuenta del cliente (rent al owner) y lo quita de `registro.clientes`. Falla con `VentasActivas` si el cliente tiene ventas. |
| `renombrar_cliente(id_cliente, nuevo_nombre)` | **Mejora propia.** Cambia el nombre de un cliente sin perder su historial. |
| `crear_cliente(nombre)` | **Mejora propia.** Ahora recorta espacios y rechaza nombres vacíos (`NombreVacio`) o de más de 30 bytes (`NombreLargo`). |

Archivos:

- `src/lib.rs`: el programa. Se copia en `src/lib.rs` del proyecto Anchor de Playground.
- `tests/registro.test.ts`: pruebas de Playground (botón **Test**) para la baja y la mejora.
- `client/client.ts`: cliente de referencia original de WayLearn.

`declare_id!("")` se deja vacío: Playground lo rellena al compilar y desplegar.
