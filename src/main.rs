use std::io;
use rand::Rng;
//use std::cmp::Ordering;

struct User<> {
    nombre: String,
    arma: String,
    vida: i64,
    dano: i64,
    sigilo: u64,
    kills: u64
}


struct Arma<>{
    arma: String,
    poder: i64
}


// Function that returns a boolean value
fn leer_csv<>(v: &mut Vec<User> ) -> bool {

   let mut rng = rand::thread_rng();
   let mut rdr = csv::Reader::from_reader(io::stdin());

    // Loop over each record.
    for result in rdr.records() {
        let record = result.expect("a CSV record");

        let field = record.as_slice();
        println!("{}",field);

        let jugador = User {
            nombre: field.to_string(),
            arma: "cuchillo".to_string(),
            vida: rng.gen_range(5..11),
            dano: rng.gen_range(1..5),
            sigilo: rng.gen_range(1..6),
            kills: 0,
        };
        v.push(jugador);

  }

  return true;

}

fn suicidio(v: &mut Vec<User>){

  let mut rng = rand::thread_rng();
  let num_suicidio = rng.gen_range(1..v.len()+1);
  let suicidado= v.remove(num_suicidio-1);
  println!("{} no pudo aguantar la presión de la guerra, y decidió quitarse la vida",suicidado.nombre);
  //println!("{}", std::any::type_name::<&rng>);
}

fn encontrar_vida(v: &mut Vec<User>){

  let mut rng = rand::thread_rng();
  let num_jugador = rng.gen_range(1..v.len()+1);
  v[num_jugador-1].vida += 4;
  println!("{} ha encontrado una ración de suministros, y lo ha utilizado para recuperar fuerzas.",v[num_jugador-1].nombre);
  //println!("{}", std::any::type_name::<&rng>);
}


fn desastre(v: &mut Vec<User>, d: &Vec<&str>){
  let mut rng = rand::thread_rng();
  let mut des = rng.gen_range(1..d.len()+1);
  let num_jugador = rng.gen_range(1..v.len()+1);
  let muerto = v.remove(num_jugador-1);
  println!("Debido a un/una {}, {} ha perdido la vida",d[des-1],muerto.nombre);
}

fn asignar_arma(v: &mut Vec<User>, b: &Vec<Arma> ) {

  let mut rng = rand::thread_rng();
  let num_jugador = rng.gen_range(1..v.len()+1);
  let num_arma = rng.gen_range(1..101);
  let mut number = 1;

  match num_arma {

        1..=40 => number = 0,
        41..=65 => number = 1,
        66..=80 => number = 2,
        81..=95 => number = 3,
        _ => number = 4,
    }

  v[num_jugador - 1].dano = v[num_jugador - 1].dano + b[number].poder;
  v[num_jugador - 1].arma = b[number].arma.clone();
  //println!("{}",b[num_arma -1].arma);

  println!("{} ha encontrado una {}, por lo que ahora tiene un daño de {}",v[num_jugador - 1].nombre,v[num_jugador - 1].arma,v[num_jugador - 1].dano);
}

fn atacar(v: &mut Vec<User>){
  let mut rng = rand::thread_rng();
  let mut ata = rng.gen_range(0..v.len());
  let mut vic = rng.gen_range(0..v.len());

  if ata == vic {
        println!("{} reflexiona sobre la matanza", v[ata].nombre);
  } else if v[ata].sigilo > v[vic].sigilo  {
        v[vic].vida -= v[ata].dano;
        if v[vic].vida <= 0{
          let muerto = v.remove(vic);
          v[ata].kills += 1;
          println!("Usando el sigilo, {} ha sorprendido a {}, y lo/a asesinado con su {}",v[ata].nombre,muerto.nombre,v[ata].arma);
          println!("Antes de morir, {} habia asesinado a {} personas...",muerto.nombre, muerto.kills);
        } else{
          println!("{} ha atacado a {} por sorpresa usando su {}, sin embargo, la víctima sobrevivió a la emboscada y escapó",v[ata].nombre,v[vic].nombre,v[ata].arma);
        }
  } else {
        v[ata].vida -= v[vic].dano;
        v[vic].vida -= v[ata].dano;
        if v[ata].vida <= 0 && v[vic].vida <= 0{
          let muerto1 = v.remove(ata);
          let muerto2 = v.remove(vic);
          println!("{} y {} se enfrentaron en una batalla, fruto de esto, ambos perdieron la vida...",muerto1.nombre,muerto2.nombre);
          println!("Antes de morir, {} habia asesinado a {} personas...",muerto1.nombre, muerto1.kills);
          println!("Antes de morir, {} habia asesinado a {} personas...",muerto2.nombre, muerto2.kills);
        }
        else if v[ata].vida <= 0{
          let muerto = v.remove(ata);
          println!("{} intentó soprender a {}, pero falló, y en su lugar fue asesinado por {} y su {}",muerto.nombre, v[vic].nombre, v[vic].nombre, v[vic].arma);
          println!("Antes de morir, {} habia asesinado a {} personas...",muerto.nombre, muerto.kills);
          v[vic].kills += 1;
        }
        else if v[vic].vida <= 0{
          let muerto = v.remove(vic);
          //ERROR BACKTRAACE
          println!("{} ha asesinado a {} utilizando su {}",v[ata].nombre,muerto.nombre,v[ata].arma);
          println!("Antes de morir, {} habia asesinado a {} personas...",muerto.nombre, muerto.kills);
          v[ata].kills += 1;
        }
        else {
          println!("{} intentó sorprender a {}, pero falló. Ambos se enfrentan y luego huyen heridos.",v[ata].nombre,v[vic].nombre);
        }
      }
 }


fn main() {


  let pistola = Arma {arma: "pistola".to_string(), poder: 3,};
  let winchester = Arma {arma: "winchester".to_string(), poder: 7,};
  let rpg = Arma  {arma: "rpg".to_string(), poder: 10,};
  let katana = Arma  {arma: "katana".to_string(), poder: 14,};
  let ak = Arma  {arma: "AK-47".to_string(), poder: 5,};

  let armitas = vec![pistola, winchester, rpg, katana, ak];
  let desastres = vec!["enfermedad","envenenamiento","hambre","terremoto"];

  let mut vec = Vec::<User>::new();
  leer_csv(&mut vec);

  /*
  println!("El tercer jugador es {}", &vec[2].nombre);
  println!("Su vida es {}", &vec[2].vida);
  vec[2].vida = 3;
  println!("Su vida es {}", &vec[2].vida);
  asignar_arma(&mut vec, &armitas);
  //println!("Number Of Cars : {}", vec.len());

  suicidio(&mut vec);
  desastre(&mut vec, &desastres); */

  let mut dias = 1;
  //println!("{}",numero);
  let mut rng = rand::thread_rng();
  while vec.len() > 1{
    println!("Día {}",dias);
    for i in 1..4{
      let numeroEvento = rng.gen_range(1..101);
      match numeroEvento {

        1..=45 => atacar(&mut vec),
        46..=65 => asignar_arma(&mut vec, &armitas),
        66..=70 => desastre(&mut vec, &desastres),
        71..=95 => encontrar_vida(&mut vec),
        _ => suicidio(&mut vec),
      }

      if vec.len() <= 1{
        break;
      }

    }
    dias +=1;

  }
  println!("La guerra ha concluido!!");
  if vec.len() == 1{
    println!("{} ha ganado la guerra, siendo el/la ultimo/a sobreviviente",vec[0].nombre);
    println!("Para sobrevivir, tuvo que asesinar a {} personas",vec[0].kills);
  } else {
    println!("No hubo sobrevivientes en la guerra gogal, fue una matanza dura e innecesaria...");
  }

}
