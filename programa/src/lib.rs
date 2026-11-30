use anchor_lang::prelude::*;

declare_id!("58YjFc4U5cT973RRBbipLTmQmEo5Qu2Xgx3upxvZXNzZ");

#[program]
pub mod registro {
    use super::*; // Importa todos los structs y enums definidos fuera del modulo

    /////////////////////////// INSTRUCCIONES ///////////////////////////
    /////////////////////////// Crear Registro ///////////////////////////
    pub fn crear_registro(context: Context<NuevoRegistro>, nombre_negocio: String) -> Result<()> {
        context.accounts.registro.set_inner(Registro {
            owner: context.accounts.owner.key(),    // caller wallet
            nombre_negocio: nombre_negocio.clone(), // .clone() porque el String se reusa en el msg!
            clientes: Vec::new(), // El negocio nace sin clientes. Guardara PDAs, no structs
            id_counter: 0,        // Contador incremental, asigna un id unico a cada cliente
        }); // Crea el struct del registro, lo serializa y lo guarda en el espacio de la cuenta

        msg!("Registro: {} creado exitosamente!", nombre_negocio); // Log de verificacion

        Ok(())
    }

    /////////////////////////// Nuevo Cliente ///////////////////////////
    // "init" no puede ser condicional: Anchor crea las cuentas antes de entrar al handler.
    // Por eso el alta del cliente es su propia instruccion, separada de registrar_venta.
    pub fn crear_cliente(context: Context<NuevoCliente>, nombre: String) -> Result<()> {
        let nombre = validar_nombre(&nombre)?; // MEJORA: nombre sin espacios sobrantes, no vacio y <= 30 bytes
        let cliente_key = context.accounts.cliente.key(); // Se lee ANTES del &mut para no solapar prestamos

        let registro = &mut context.accounts.registro;

        // El id no es un argumento: lo asigna el programa. El contexto ya derivo la cuenta a
        // partir de este mismo valor, asi que aqui solo se confirma en el estado.
        let id_cliente = registro.id_counter + 1;
        registro.id_counter = id_cliente;
        registro.clientes.push(cliente_key); // El registro guarda la PDA del cliente, no sus datos

        context.accounts.cliente.set_inner(Cliente {
            id_cliente,
            nombre: nombre.clone(), // .clone() para no ceder la propiedad porque el String se reusa en el msg!
            compras: 0,             // Nace sin compras: registrar_venta es quien incrementa
            historial: Vec::new(),
        });

        msg!("Cliente {} creado con id: {}", nombre, id_cliente); // Log de verificacion

        Ok(())
    }

    /////////////////////////// Eliminar Cliente (Dia 5) ///////////////////////////
    // Baja condicionada: el contexto BajaCliente solo deja pasar a un cliente sin ventas
    // activas (compras == 0 y historial vacio). Si tiene ventas, falla con VentasActivas.
    // "close = owner" cierra la cuenta del cliente y devuelve su rent al owner.
    pub fn eliminar_cliente(context: Context<BajaCliente>, _id_cliente: u16) -> Result<()> {
        let cliente_key = context.accounts.cliente.key();
        let id = context.accounts.cliente.id_cliente;

        let registro = &mut context.accounts.registro;
        // Se quita la PDA del indice del registro. id_counter NO se reduce: los ids nunca
        // se reutilizan, asi una PDA cerrada no puede confundirse con un cliente nuevo.
        registro.clientes.retain(|&k| k != cliente_key);

        msg!("Cliente con id: {} eliminado del registro", id);

        Ok(())
    }

    /////////////////////////// Renombrar Cliente (MEJORA) ///////////////////////////
    // Mejora propia: corregir el nombre de un cliente existente sin borrarlo ni perder
    // su historial. Aplica la misma validacion que crear_cliente.
    pub fn renombrar_cliente(
        context: Context<RenombrarCliente>,
        _id_cliente: u16,
        nuevo_nombre: String,
    ) -> Result<()> {
        let nuevo_nombre = validar_nombre(&nuevo_nombre)?;
        let cliente = &mut context.accounts.cliente;
        let viejo_nombre = std::mem::replace(&mut cliente.nombre, nuevo_nombre);

        msg!(
            "Cliente con id: {} renombrado de: {}, a: {}",
            cliente.id_cliente,
            viejo_nombre,
            cliente.nombre
        );

        Ok(())
    }

    /////////////////////////// Registrar Venta ///////////////////////////
    // id_cliente y sku no se usan en el cuerpo: viajan al contexto para derivar y validar
    // las cuentas. Ver NuevaVenta.
    pub fn registrar_venta(
        context: Context<NuevaVenta>,
        _id_cliente: u16,
        sku: String,
        descripcion: String,
        monto: u32,
    ) -> Result<()> {
        context.accounts.venta.set_inner(Venta {
            sku,
            descripcion,
            monto,
        }); // Serializa y guarda el struct en la cuenta de la venta

        let venta_key = context.accounts.venta.key(); // Se lee ANTES del &mut de cliente

        let cliente = &mut context.accounts.cliente;

        cliente.historial.push(venta_key); // El historial guarda PDAs, no structs completos
        cliente.compras += 1;

        msg!(
            "Venta registrada para el cliente con id: {}",
            cliente.id_cliente
        ); // Log de verificacion

        Ok(())
    }

    /////////////////////////// Hacer Devolucion ///////////////////////////
    // El contexto EliminarVenta lleva "close = owner": la cuenta de la venta se cierra al final
    // y su rent vuelve al owner.
    pub fn hacer_devolucion(
        context: Context<EliminarVenta>,
        _id_cliente: u16,
        sku: String,
    ) -> Result<()> {
        let venta_key = context.accounts.venta.key(); // Se lee ANTES del &mut de cliente

        let cliente = &mut context.accounts.cliente;

        require!(cliente.historial.contains(&venta_key), Errores::NoSKU);
        // La venta existe y pertenece a este cliente (lo garantizan las seeds), pero el historial
        // es el indice de lectura: si la referencia no esta, restar compras lo desincronizaria.

        cliente.historial.retain(|&k| k != venta_key); // Quita la referencia del historial
        cliente.compras -= 1;

        msg!(
            "Venta con sku: {}, devuelta por el cliente con id: {}",
            sku,
            cliente.id_cliente
        );

        Ok(())
    }

    /////////////////////////// Cambiar Monto ///////////////////////////
    // La cuenta de la venta llega ya validada por el contexto: no hay que recorrer ningun vector
    // ni reconstruir la cadena a mano.
    pub fn cambiar_monto(
        context: Context<ModificarVenta>,
        _id_cliente: u16,
        sku: String,
        nuevo_monto: u32,
    ) -> Result<()> {
        let venta = &mut context.accounts.venta;
        let viejo_monto = venta.monto;
        venta.monto = nuevo_monto;

        msg!(
            "El monto de la venta con sku: {}, paso de: {}, a: {}",
            sku,
            viejo_monto,
            nuevo_monto
        );

        Ok(())
    }
}

/////////////////////////// Codigos de Error ///////////////////////////
#[error_code]
pub enum Errores {
    #[msg("Error, no eres el owner del registro")]
    NoOwner,
    #[msg("Error, la venta no esta en el historial del cliente")]
    NoSKU,
    #[msg("Error, el cliente tiene ventas activas: haz las devoluciones antes de eliminarlo")]
    VentasActivas,
    #[msg("Error, el nombre del cliente no puede estar vacio")]
    NombreVacio,
    #[msg("Error, el nombre del cliente admite hasta 30 bytes")]
    NombreLargo,
}

/////////////////////////// Validaciones (MEJORA) ///////////////////////////
pub const MAX_NOMBRE: usize = 30; // Igual que #[max_len(30)] de Cliente.nombre

// Recorta espacios y exige un nombre no vacio que quepa en el espacio reservado.
fn validar_nombre(nombre: &str) -> Result<String> {
    let limpio = nombre.trim();
    require!(!limpio.is_empty(), Errores::NombreVacio);
    require!(limpio.len() <= MAX_NOMBRE, Errores::NombreLargo); // len() cuenta bytes UTF-8
    Ok(limpio.to_string())
}

/////////////////////////// CUENTAS ///////////////////////////
/////////////////////////// Registro ///////////////////////////

#[account]
#[derive(InitSpace)]
pub struct Registro {
    pub owner: Pubkey, // pub: has_one = owner necesita leer este campo desde el contexto

    #[max_len(30)]
    nombre_negocio: String,

    #[max_len(10)] // Guarda PDAs (32 bytes c/u), no structs completos
    clientes: Vec<Pubkey>,

    id_counter: u16,
}

/////////////////////////// Cliente ///////////////////////////

#[account]
#[derive(InitSpace, PartialEq)]
pub struct Cliente {
    id_cliente: u16,

    #[max_len(30)]
    nombre: String,

    compras: u16,

    #[max_len(10)]
    historial: Vec<Pubkey>,
}

/////////////////////////// Venta ///////////////////////////

#[account]
#[derive(InitSpace, PartialEq)]
pub struct Venta {
    #[max_len(5)]
    sku: String,

    #[max_len(50)]
    descripcion: String,

    monto: u32,
}

/////////////////////////// CONTEXTOS ///////////////////////////
/*
La jerarquia del modelo vive en las seeds:

    registro  <- [b"registro", nombre_negocio, owner]
    cliente   <- [b"cliente",  registro, id_cliente]
    venta     <- [b"venta",    cliente,  sku]

Cada cuenta se deriva de su padre, asi que la pertenencia queda garantizada por construccion:
si la direccion coincide, el cliente ES de ese registro. Por eso ya no hace falta recorrer
el vector para validar; los vectores quedan como indice de lectura para el frontend.

El "has_one = owner" cierra la cadena por arriba: comprueba que registro.owner == owner.key(),
es decir, que quien firma es el dueño del registro desde el que se deriva todo lo demas.
*/

/////////////////////////// Nuevo Registro ///////////////////////////
/// Instruccion: crear_registro

#[derive(Accounts)]
#[instruction(nombre_negocio: String)]
pub struct NuevoRegistro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = Registro::INIT_SPACE + 8,
        seeds = [b"registro", nombre_negocio.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub registro: Account<'info, Registro>,

    pub system_program: Program<'info, System>,
}

/////////////////////////// Nuevo Cliente ///////////////////////////
/// Instruccion: crear_cliente

#[derive(Accounts)]
pub struct NuevoCliente<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut, has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>,

    #[account(
        init,
        payer = owner,
        space = Cliente::INIT_SPACE + 8,
        // El id sale del contador del propio registro: el programa lo asigna, nadie lo envia.
        // to_le_bytes() porque un u16 no tiene as_bytes(): ese metodo es de String/str
        seeds = [b"cliente", registro.key().as_ref(), (registro.id_counter + 1).to_le_bytes().as_ref()],
        bump
    )]
    pub cliente: Account<'info, Cliente>,

    pub system_program: Program<'info, System>,
}

/////////////////////////// Baja Cliente ///////////////////////////
/// Instruccion: eliminar_cliente -> cierra la cuenta del cliente

#[derive(Accounts)]
#[instruction(id_cliente: u16)]
pub struct BajaCliente<'info> {
    #[account(mut)]
    pub owner: Signer<'info>, // mut: recibe el rent de la cuenta cerrada

    #[account(mut, has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>, // mut: se quita el cliente de su vector

    #[account(
        mut,
        close = owner,
        seeds = [b"cliente", registro.key().as_ref(), id_cliente.to_le_bytes().as_ref()],
        bump,
        // La condicion de la baja: sin ventas activas
        constraint = cliente.compras == 0 && cliente.historial.is_empty() @ Errores::VentasActivas
    )]
    pub cliente: Account<'info, Cliente>,
}

/////////////////////////// Renombrar Cliente ///////////////////////////
/// Instruccion: renombrar_cliente

#[derive(Accounts)]
#[instruction(id_cliente: u16)]
pub struct RenombrarCliente<'info> {
    pub owner: Signer<'info>, // Sin mut: no paga nada, el espacio del nombre ya esta reservado

    #[account(has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>,

    #[account(
        mut,
        seeds = [b"cliente", registro.key().as_ref(), id_cliente.to_le_bytes().as_ref()],
        bump
    )]
    pub cliente: Account<'info, Cliente>,
}

/////////////////////////// Nueva Venta ///////////////////////////
/// Instruccion: registrar_venta

#[derive(Accounts)]
#[instruction(id_cliente: u16, sku: String)]
pub struct NuevaVenta<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>, // Sin mut: solo se lee para derivar al cliente

    #[account(
        mut,
        seeds = [b"cliente", registro.key().as_ref(), id_cliente.to_le_bytes().as_ref()],
        bump
    )]
    pub cliente: Account<'info, Cliente>,

    #[account(
        init,
        payer = owner,
        space = Venta::INIT_SPACE + 8,
        // El SKU entra en los seeds: un cliente no puede repetir el mismo producto
        seeds = [b"venta", cliente.key().as_ref(), sku.as_bytes()],
        bump
    )]
    pub venta: Account<'info, Venta>,

    pub system_program: Program<'info, System>,
}

/////////////////////////// Modificar Venta ///////////////////////////
/// Instruccion: cambiar_monto

#[derive(Accounts)]
#[instruction(id_cliente: u16, sku: String)]
pub struct ModificarVenta<'info> {
    pub owner: Signer<'info>,

    #[account(has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>,

    #[account(
        seeds = [b"cliente", registro.key().as_ref(), id_cliente.to_le_bytes().as_ref()],
        bump
    )]
    pub cliente: Account<'info, Cliente>, // Sin mut: solo se lee, para derivar la venta

    #[account(
        mut,
        seeds = [b"venta", cliente.key().as_ref(), sku.as_bytes()],
        bump
    )]
    pub venta: Account<'info, Venta>,
}

/////////////////////////// Eliminar Venta ///////////////////////////
/// Instruccion: hacer_devolucion -> cierra la cuenta

#[derive(Accounts)]
#[instruction(id_cliente: u16, sku: String)]
pub struct EliminarVenta<'info> {
    #[account(mut)]
    pub owner: Signer<'info>, // mut: recibe el rent de la cuenta cerrada

    #[account(has_one = owner @ Errores::NoOwner)]
    pub registro: Account<'info, Registro>, // Sin mut: el registro no cambia en una devolucion

    #[account(
        mut,
        seeds = [b"cliente", registro.key().as_ref(), id_cliente.to_le_bytes().as_ref()],
        bump
    )]
    pub cliente: Account<'info, Cliente>,

    #[account(
        mut,
        close = owner,
        seeds = [b"venta", cliente.key().as_ref(), sku.as_bytes()],
        bump
    )]
    pub venta: Account<'info, Venta>,
}
