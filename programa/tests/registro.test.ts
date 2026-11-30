// Pruebas para Solana Playground (tests/registro.test.ts).
// No hacen falta imports: web3, anchor, pg y assert estan disponibles globalmente.
// Ejecutar con el boton "Test" despues de Build + Deploy en Devnet.

describe("Registro de ventas: baja de cliente y renombrar cliente", () => {
  const owner = pg.wallet.publicKey;
  const programId = pg.program.programId;
  // Nombre unico en cada corrida: la PDA del registro depende del nombre y del owner
  const negocio = "Test " + Date.now().toString().slice(-8);

  const u16 = (n: number) => {
    const b = Buffer.alloc(2);
    b.writeUInt16LE(n);
    return b;
  };
  const [registro] = web3.PublicKey.findProgramAddressSync(
    [Buffer.from("registro"), Buffer.from(negocio), owner.toBuffer()],
    programId
  );
  const pdaCliente = (id: number) =>
    web3.PublicKey.findProgramAddressSync(
      [Buffer.from("cliente"), registro.toBuffer(), u16(id)],
      programId
    )[0];
  const pdaVenta = (cliente: web3.PublicKey, sku: string) =>
    web3.PublicKey.findProgramAddressSync(
      [Buffer.from("venta"), cliente.toBuffer(), Buffer.from(sku)],
      programId
    )[0];

  const cliente1 = pdaCliente(1);
  const venta = pdaVenta(cliente1, "CAF01");

  // Espera que la promesa falle con el codigo de error indicado
  async function debeFallar(promesa: Promise<unknown>, codigo: string) {
    try {
      await promesa;
    } catch (error) {
      const texto = String(error) + JSON.stringify((error as any)?.logs ?? []);
      assert(texto.includes(codigo), "Se esperaba " + codigo + " y llego: " + texto);
      return;
    }
    assert.fail("La transaccion debia fallar con " + codigo);
  }

  it("crea el registro", async () => {
    const tx = await pg.program.methods
      .crearRegistro(negocio)
      .accounts({ owner, registro, systemProgram: web3.SystemProgram.programId })
      .rpc({ commitment: "confirmed" });
    console.log("crear_registro:", tx);
    const cuenta = await pg.program.account.registro.fetch(registro, "confirmed");
    assert.equal(cuenta.nombreNegocio, negocio);
  });

  it("MEJORA: rechaza un cliente con nombre vacio", async () => {
    await debeFallar(
      pg.program.methods
        .crearCliente("   ")
        .accounts({ owner, registro, cliente: cliente1, systemProgram: web3.SystemProgram.programId })
        .rpc({ commitment: "confirmed" }),
      "NombreVacio"
    );
  });

  it("MEJORA: crea el cliente con el nombre recortado", async () => {
    const tx = await pg.program.methods
      .crearCliente("  Ana  ")
      .accounts({ owner, registro, cliente: cliente1, systemProgram: web3.SystemProgram.programId })
      .rpc({ commitment: "confirmed" });
    console.log("crear_cliente:", tx);
    const cuenta = await pg.program.account.cliente.fetch(cliente1, "confirmed");
    assert.equal(cuenta.nombre, "Ana");
    assert.equal(cuenta.idCliente, 1);
  });

  it("MEJORA: renombra el cliente", async () => {
    const tx = await pg.program.methods
      .renombrarCliente(1, "Ana Lopez")
      .accounts({ owner, registro, cliente: cliente1 })
      .rpc({ commitment: "confirmed" });
    console.log("renombrar_cliente:", tx);
    const cuenta = await pg.program.account.cliente.fetch(cliente1, "confirmed");
    assert.equal(cuenta.nombre, "Ana Lopez");
  });

  it("MEJORA: rechaza renombrar con un nombre de mas de 30 bytes", async () => {
    await debeFallar(
      pg.program.methods
        .renombrarCliente(1, "X".repeat(31))
        .accounts({ owner, registro, cliente: cliente1 })
        .rpc({ commitment: "confirmed" }),
      "NombreLargo"
    );
  });

  it("registra una venta", async () => {
    const tx = await pg.program.methods
      .registrarVenta(1, "CAF01", "Cafe americano", 50)
      .accounts({ owner, registro, cliente: cliente1, venta, systemProgram: web3.SystemProgram.programId })
      .rpc({ commitment: "confirmed" });
    console.log("registrar_venta:", tx);
    const cuenta = await pg.program.account.cliente.fetch(cliente1, "confirmed");
    assert.equal(cuenta.compras, 1);
  });

  it("DIA 5: no elimina un cliente con ventas activas", async () => {
    await debeFallar(
      pg.program.methods
        .eliminarCliente(1)
        .accounts({ owner, registro, cliente: cliente1 })
        .rpc({ commitment: "confirmed" }),
      "VentasActivas"
    );
  });

  it("hace la devolucion de la venta", async () => {
    const tx = await pg.program.methods
      .hacerDevolucion(1, "CAF01")
      .accounts({ owner, registro, cliente: cliente1, venta })
      .rpc({ commitment: "confirmed" });
    console.log("hacer_devolucion:", tx);
    const cuenta = await pg.program.account.cliente.fetch(cliente1, "confirmed");
    assert.equal(cuenta.compras, 0);
  });

  it("DIA 5: elimina el cliente sin ventas y cierra su cuenta", async () => {
    const tx = await pg.program.methods
      .eliminarCliente(1)
      .accounts({ owner, registro, cliente: cliente1 })
      .rpc({ commitment: "confirmed" });
    console.log("eliminar_cliente:", tx);
    const cuenta = await pg.program.account.cliente.fetchNullable(cliente1, "confirmed");
    assert.equal(cuenta, null);
    const reg = await pg.program.account.registro.fetch(registro, "confirmed");
    assert.equal(reg.clientes.length, 0);
    assert.equal(reg.idCounter, 1); // El id no se reutiliza
  });
});
