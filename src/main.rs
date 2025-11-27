use std::{
    env,
    error::Error,
    io::{Read, Write},
    net::TcpStream,
};

use crate::options::Options;
//use crate::packet::TCPPacket;
//use http::{self, Request};
mod options;
mod packet;

const BUF_SIZE: usize = 256;

fn main() {
    if let Err(e) = run_program() {
        println!("{}", e);
    }
}

fn run_program() -> Result<(), Box<dyn Error>> {
    let options = Options::from_args(env::args())?;

    println!("{:?}", options);

    //let socket = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);

    let mut stream = TcpStream::connect(options.get_uri())?;

    let mut buf = [0; BUF_SIZE];

    //let packet: TCPPacket = TCPPacket::new(stream.local_addr()?.port(), 3001);

    let mut file = options.open_file()?;

    stream.write(options.into_request().as_bytes())?;

    println!("READING FROM SERVER!");

    while let Ok(len) = stream.read(&mut buf) {
        file.write(&buf[0..len])?;

        if len == 0 {
            break;
        }
    }

    Ok(())
}

/*
    stream.write(&packet.syn_packet())?;

    stream.read(&mut buf)?;

    for i in 0..BUF_SIZE {
        print!("{}", buf[i] as char);
    }

    println!();

    stream.write(&packet.ack_packet())?;


    //}
*/
