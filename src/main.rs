use esp_idf_svc::hal::prelude::*;
use esp_idf_svc::hal::spi::{SpiDriver, SpiDriverConfig, config::Config};
use esp_idf_svc::hal::gpio::AnyIOPin;

use esp_idf_svc::wifi::{EspWifi, BlockingWifi, ClientConfiguration, Configuration};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

use smart_leds::{RGB8, SmartLedsWrite};
use apa102_spi::Apa102;

use std::net::UdpSocket;

const WIFI_SSID: &str = "";
const WIFI_PASS: &str = "";
const NUM_LEDS: usize = 144;
const UDP_PORT: u16 = 7777;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();
    let sysloop = EspSystemEventLoop::take().unwrap();
    let nvs = EspDefaultNvsPartition::take().unwrap();

    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sysloop.clone(), Some(nvs)).unwrap(),
        sysloop
    ).unwrap();

    wifi.set_configuration(&Configuration::Client((ClientConfiguration {
        ssid: WIFI_SSID.try_into().unwrap(),
        password: WIFI_PASS.try_into().unwrap(),
        ..Default::default()
    }))).unwrap();

    wifi.start().unwrap();
    match wifi.connect() {
        Ok(_) => log::info!("Connected to wifi"),
        Err(e) => log::info!("Couldn't connect to wifi: {e}")
    }
    wifi.wait_netif_up().unwrap();

    let ip = wifi.wifi().sta_netif().get_ip_info().unwrap().ip;

    let spi_driver = SpiDriver::new(
        peripherals.spi2,
        peripherals.pins.gpio12, // clock
        peripherals.pins.gpio11, // data (MOSI)
        None::<AnyIOPin>,        // MISO (unused)ca
        &SpiDriverConfig::default(),
    )
    .unwrap();

    let config = Config::default();
    let spi_bus = esp_idf_svc::hal::spi::SpiBusDriver::new(spi_driver, &config).unwrap();

    let socket = UdpSocket::bind(format!("0.0.0.0:{}", UDP_PORT)).unwrap();
    socket.set_nonblocking(true).unwrap();
    log::info!("Listening on {}:{}", ip, UDP_PORT);

    let mut led_strip = Apa102::new(spi_bus);

    let mut buf = vec![0u8; NUM_LEDS * 3];
    let mut pixels = vec![RGB8::new(0, 0, 0); NUM_LEDS];

    loop {
        match socket.recv(&mut buf) {
            Ok(len) => {
                if len >= NUM_LEDS * 3 {
                    for i in 0..NUM_LEDS {
                        pixels[i] = RGB8::new(                        
                                buf[i * 3],
                                buf[i * 3 + 1],
                                buf[i * 3 + 2]
                        );
                    }
                        led_strip.write(pixels.iter().cloned()).unwrap();
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => {
                log::info!("Error on socket recv: {e}");
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}