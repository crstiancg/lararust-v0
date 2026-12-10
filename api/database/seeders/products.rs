use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::{Product, ProductStatus};

use ProductStatus::{Active, Archived, Draft};

pub async fn products() -> laravel::Result<()> {
    let catalog = [
        (
            "Mechanical Keyboard",
            "Hot-swappable 75% board with tactile switches.",
            "129.99",
            42,
            Active,
        ),
        (
            "4K Monitor",
            "27-inch IPS panel with USB-C power delivery.",
            "449.00",
            15,
            Active,
        ),
        (
            "Ergonomic Mouse",
            "Vertical wireless mouse with adjustable DPI.",
            "59.90",
            120,
            Active,
        ),
        (
            "Standing Desk",
            "Electric sit-stand desk, 160 x 80 cm.",
            "389.00",
            8,
            Active,
        ),
        (
            "Noise Cancelling Headphones",
            "Over-ear Bluetooth headphones, 30 hour battery.",
            "279.00",
            33,
            Active,
        ),
        (
            "Webcam 1080p",
            "Full HD webcam with a privacy shutter.",
            "69.50",
            0,
            Active,
        ),
        (
            "USB-C Docking Station",
            "11-in-1 dock with dual HDMI and Ethernet.",
            "149.00",
            27,
            Active,
        ),
        (
            "Laptop Stand",
            "Foldable aluminium stand for 13 to 17 inch laptops.",
            "39.99",
            200,
            Active,
        ),
        (
            "Desk Lamp",
            "LED lamp with adjustable colour temperature.",
            "44.95",
            64,
            Active,
        ),
        (
            "Wireless Charger",
            "15W Qi charging pad with a braided cable.",
            "24.99",
            150,
            Active,
        ),
        (
            "Portable SSD 1TB",
            "USB 3.2 external drive, 1050 MB/s reads.",
            "119.00",
            0,
            Active,
        ),
        (
            "Office Chair",
            "Mesh back chair with lumbar support.",
            "259.00",
            12,
            Active,
        ),
        (
            "Bluetooth Speaker",
            "Waterproof speaker with 12 hour playtime.",
            "79.00",
            58,
            Active,
        ),
        (
            "Smart Power Strip",
            "Six outlets with app-controlled schedules.",
            "34.50",
            76,
            Active,
        ),
        (
            "Microphone USB",
            "Cardioid condenser microphone for podcasts.",
            "99.00",
            21,
            Draft,
        ),
        (
            "Monitor Arm",
            "Gas spring arm that holds up to 9 kg.",
            "89.00",
            35,
            Draft,
        ),
        (
            "Cable Organizer Kit",
            "Velcro ties, clips, and a cable sleeve.",
            "12.99",
            300,
            Draft,
        ),
        (
            "Graphics Tablet",
            "10-inch pen tablet with 8192 pressure levels.",
            "74.00",
            0,
            Draft,
        ),
        (
            "Mini Projector",
            "720p portable projector, first generation.",
            "199.00",
            5,
            Archived,
        ),
        (
            "Wired Earbuds",
            "Discontinued in-ear model with a 3.5 mm jack.",
            "14.00",
            18,
            Archived,
        ),
    ];

    for (name, description, price, stock, status) in catalog {
        let price: Decimal = price.parse()?;

        create!(Product {
            name,
            slug: name.to_lowercase().replace(' ', "-"),
            description,
            price,
            stock,
            status,
        })
        .await?;
    }

    Ok(())
}
