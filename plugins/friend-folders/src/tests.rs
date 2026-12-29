use super::*;
use plugins::testing::Client;

fn con(carpetas: &[&str]) -> Carpetas {
    let mut plugin = Carpetas {
        nombre_nuevas: "Nueva".into(),
        ..Carpetas::default()
    };
    for nombre in carpetas {
        plugin.crea((*nombre).to_owned(), GRIS, false);
    }
    plugin
}

#[test]
fn abrir_una_cierra_las_demas_solo_si_se_pide() {
    let abiertas = |plugin: &Carpetas| {
        plugin
            .carpetas
            .iter()
            .map(|carpeta| carpeta.abierta)
            .collect::<Vec<_>>()
    };
    let mut plugin = con(&["Wired", "Tradeo"]);
    plugin.alterna(1);
    plugin.alterna(2);
    assert_eq!(abiertas(&plugin), [true, true]);
    plugin.cerrar_demas = true;
    plugin.alterna(1);
    plugin.alterna(1);
    assert_eq!(abiertas(&plugin), [true, false]);
}

#[test]
fn un_amigo_esta_en_una_sola_carpeta() {
    let mut plugin = con(&["Wired", "Tradeo"]);
    plugin.crea("Otros".into(), GRIS, true);
    plugin.una(1).expect("existe").amigos.push(7);
    assert_eq!(
        (plugin.de(7).map(|c| c.id), plugin.de(8).map(|c| c.id)),
        (Some(1), Some(3))
    );
    plugin.saca(7);
    assert_eq!(plugin.de(7).map(|c| c.id), Some(3));
}

#[test]
fn una_carpeta_arrastrada_ocupa_el_sitio_de_la_otra() {
    let mut plugin = con(&["a", "b", "c"]);
    let orden = |plugin: &Carpetas| plugin.carpetas.iter().map(|c| c.id).collect::<Vec<_>>();
    plugin.mueve(1, 3);
    assert_eq!(orden(&plugin), [2, 3, 1]);
    plugin.mueve(1, 2);
    assert_eq!(orden(&plugin), [1, 2, 3]);
    plugin.mueve(1, 9);
    plugin.mueve(9, 1);
    assert_eq!(orden(&plugin), [1, 2, 3]);
}

#[test]
fn meter_mueve_al_amigo_y_nunca_lo_repite() {
    let mut plugin = con(&["Wired", "Tradeo"]);
    plugin.crea("Otros".into(), GRIS, true);
    plugin.mete(7, 1);
    plugin.mete(7, 2);
    plugin.mete(7, 2);
    assert_eq!(
        plugin
            .carpetas
            .iter()
            .map(|c| c.amigos.len())
            .collect::<Vec<_>>(),
        [0, 1, 0]
    );
    plugin.mete(7, 3);
    assert!(plugin.carpetas.iter().all(|c| c.amigos.is_empty()));
}

#[test]
fn la_barra_abre_y_cierra_con_un_clic() {
    let mut plugin = con(&["Wired", "Tradeo"]);
    plugin.crea("Otros".into(), GRIS, true);
    plugin.mete(7, 1);
    let mut client = Client::with(plugin);
    client.happens(FriendBarClick { tab: 1 });
    assert!(client.plugin().carpetas[0].abierta);
    let barra = |abierta| {
        move |barra: &mut BarPlan| {
            let icono = || image!("ico_carpeta.png");
            barra
                .tab(1, "Wired")
                .color(GRIS)
                .icon(icono())
                .holding(&[7])
                .open(abierta);
            barra.tab(2, "Tradeo").color(GRIS).icon(icono());
            barra
                .tab(3, "Otros")
                .color(GRIS)
                .icon(icono())
                .holding_the_rest();
        }
    };
    assert!(client.did(|| FriendBar.arrange(barra(true))));
    client.forget();
    client.happens(FriendBarClick { tab: 1 });
    assert!(client.did(|| FriendBar.arrange(barra(false))));
}

#[test]
fn el_boton_del_amigo_lo_mete_y_lo_saca() {
    let mut client = Client::with(con(&["Wired", "Tradeo"]));
    let alma = client.has_friend("Alma");
    for (pulsada, quedan) in [(2, [0, 1]), (1, [1, 0]), (1, [0, 0])] {
        client.choose("Put in a folder", &alma);
        client.open(Carpetas::FICHA).click_figure(pulsada);
        assert_eq!(
            client
                .plugin()
                .carpetas
                .iter()
                .map(|c| c.amigos.len())
                .collect::<Vec<_>>(),
            quedan
        );
        assert!(client.plugin().eligiendo.is_none(), "se cierra al elegir");
    }
}

#[test]
fn la_tira_se_cierra_sin_cambiar_nada() {
    let mut client = Client::with(con(&["Wired"]));
    let alma = client.has_friend("Alma");
    client.choose("Put in a folder", &alma);
    client.choose("Put in a folder", &alma);
    assert!(
        client.plugin().eligiendo.is_none(),
        "otro clic en el botón la cierra"
    );
    client.choose("Put in a folder", &alma);
    client.open(Carpetas::FICHA).click("Cancel");
    assert!(client.plugin().eligiendo.is_none() && client.plugin().carpetas[0].amigos.is_empty());
}
