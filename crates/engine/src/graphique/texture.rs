use anyhow::Context;

pub struct ImageRgba {
    pub pixels: Vec<u8>,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Charge une image PNG/RGBA depuis le disque (textures custom M3g).
pub fn charger_image(chemin: &std::path::Path) -> anyhow::Result<ImageRgba> {
    let octets = std::fs::read(chemin)
        .with_context(|| format!("lecture de l'image {}", chemin.display()))?;
    let image = ::image::load_from_memory(&octets)
        .with_context(|| format!("décodage de l'image {}", chemin.display()))?
        .to_rgba8();
    let (largeur, hauteur) = image.dimensions();
    Ok(ImageRgba {
        pixels: image.into_raw(),
        largeur,
        hauteur,
    })
}

pub fn creer_groupe_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    disposition: &wgpu::BindGroupLayout,
    image: Option<&ImageRgba>,
) -> wgpu::BindGroup {
    let blanc = ImageRgba {
        pixels: vec![255; 4],
        largeur: 1,
        hauteur: 1,
    };
    let image = image.unwrap_or(&blanc);

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texture couleur"),
        size: wgpu::Extent3d {
            width: image.largeur,
            height: image.hauteur,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &image.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(image.largeur * 4),
            rows_per_image: Some(image.hauteur),
        },
        wgpu::Extent3d {
            width: image.largeur,
            height: image.hauteur,
            depth_or_array_layers: 1,
        },
    );

    let vue = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let echantillon = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("echantillon couleur"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("groupe texture"),
        layout: disposition,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&vue),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&echantillon),
            },
        ],
    })
}
