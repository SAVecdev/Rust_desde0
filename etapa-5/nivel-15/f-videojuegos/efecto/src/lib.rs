//! Dibuja una ciudad de noche junto al agua con la tarjeta gráfica, sin ventana.
use bytemuck::{Pod, Zeroable};
use image::RgbaImage;
use std::error::Error;
use wgpu::util::DeviceExt;

/// Un rectángulo o un círculo. El orden es el que espera `escena.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Pieza {
    pub centro: [f32; 2],
    pub mitad: [f32; 2],
    pub color: [f32; 3],
    pub redonda: f32,
}

/// Lo que cambia en cada imagen. Los huecos ocupan hasta 16 bytes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Ajustes {
    pub tiempo: f32,
    pub orilla: f32,
    pub fuerza: f32,
    pub hueco: f32,
}

const FORMATO: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

pub struct Pintor {
    aparato: wgpu::Device,
    cola: wgpu::Queue,
    pub nombre: String,
    escena: wgpu::RenderPipeline,
    reflejo: wgpu::RenderPipeline,
    muestreo: wgpu::Sampler,
}

impl Pintor {
    pub async fn nuevo() -> Result<Self, Box<dyn Error>> {
        let instancia = wgpu::Instance::default();
        let adaptador = instancia
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await?;
        let (aparato, cola) = adaptador
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;

        let escena = tuberia(
            &aparato,
            wgpu::include_wgsl!("escena.wgsl"),
            &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Pieza>() as u64,
                // Avanza una pieza por cada copia, no por cada esquina.
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x2, 1 => Float32x2, 2 => Float32x3, 3 => Float32
                ],
            })],
        );
        let reflejo = tuberia(&aparato, wgpu::include_wgsl!("reflejo.wgsl"), &[]);
        let muestreo = aparato.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Ok(Self {
            nombre: adaptador.get_info().name,
            aparato,
            cola,
            escena,
            reflejo,
            muestreo,
        })
    }

    fn lienzo(&self, ancho: u32, alto: u32) -> wgpu::Texture {
        self.aparato.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: ancho,
                height: alto,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMATO,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// Dibuja la escena, le pasa el efecto por encima y trae la imagen.
    pub fn pintar(
        &self,
        ancho: u32,
        alto: u32,
        piezas: &[Pieza],
        ajustes: Ajustes,
    ) -> Result<RgbaImage, Box<dyn Error>> {
        let d = &self.aparato;
        let bufer = |datos: &[u8], usage| {
            d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: datos,
                usage,
            })
        };
        let de_piezas = bufer(bytemuck::cast_slice(piezas), wgpu::BufferUsages::VERTEX);
        let de_ajustes = bufer(bytemuck::bytes_of(&ajustes), wgpu::BufferUsages::UNIFORM);
        let (primera, final_) = (self.lienzo(ancho, alto), self.lienzo(ancho, alto));
        let vista_primera = primera.create_view(&Default::default());
        let vista_final = final_.create_view(&Default::default());
        let enlaces = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.reflejo.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&vista_primera),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.muestreo),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: de_ajustes.as_entire_binding(),
                },
            ],
        });

        // Hasta aquí solo hemos preparado. Ahora se escribe la lista de órdenes.
        let mut ordenes = d.create_command_encoder(&Default::default());
        {
            let noche = wgpu::Color {
                r: 0.004,
                g: 0.006,
                b: 0.03,
                a: 1.0,
            };
            let mut pase = empezar(&mut ordenes, &vista_primera, noche);
            pase.set_pipeline(&self.escena);
            pase.set_vertex_buffer(0, de_piezas.slice(..));
            pase.draw(0..6, 0..piezas.len() as u32); // seis esquinas, tantas copias
        }
        {
            let mut pase = empezar(&mut ordenes, &vista_final, wgpu::Color::BLACK);
            pase.set_pipeline(&self.reflejo);
            pase.set_bind_group(0, &enlaces, &[]);
            pase.draw(0..3, 0..1);
        }
        self.traer(ordenes, &final_)
    }

    /// Envía las órdenes, espera y copia la imagen a nuestra memoria.
    fn traer(
        &self,
        mut ordenes: wgpu::CommandEncoder,
        lienzo: &wgpu::Texture,
    ) -> Result<RgbaImage, Box<dyn Error>> {
        let (ancho, alto) = (lienzo.width(), lienzo.height());
        // Cada fila copiada tiene que ocupar un múltiplo de 256 bytes.
        let fila = (ancho * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let copia = self.aparato.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(fila) * u64::from(alto),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        ordenes.copy_texture_to_buffer(
            lienzo.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &copia,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(fila),
                    rows_per_image: None,
                },
            },
            lienzo.size(),
        );
        self.cola.submit([ordenes.finish()]);
        copia.slice(..).map_async(wgpu::MapMode::Read, |_| ());
        self.aparato.poll(wgpu::PollType::wait_indefinitely())?;

        let datos = copia.slice(..).get_mapped_range()?;
        let mut pixeles = Vec::with_capacity((ancho * alto * 4) as usize);
        for f in datos.chunks_exact(fila as usize) {
            pixeles.extend_from_slice(&f[..(ancho * 4) as usize]);
        }
        RgbaImage::from_raw(ancho, alto, pixeles).ok_or_else(|| "tamaño inesperado".into())
    }
}

fn empezar<'a>(
    ordenes: &'a mut wgpu::CommandEncoder,
    vista: &wgpu::TextureView,
    fondo: wgpu::Color,
) -> wgpu::RenderPass<'a> {
    ordenes.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: vista,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(fondo),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    })
}

fn tuberia(
    aparato: &wgpu::Device,
    texto: wgpu::ShaderModuleDescriptor<'_>,
    buferes: &[Option<wgpu::VertexBufferLayout<'_>>],
) -> wgpu::RenderPipeline {
    let modulo = aparato.create_shader_module(texto);
    aparato.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None, // que lo deduzca del sombreador
        vertex: wgpu::VertexState {
            module: &modulo,
            entry_point: Some("vertice"),
            compilation_options: Default::default(),
            buffers: buferes,
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &modulo,
            entry_point: Some("pixel"),
            compilation_options: Default::default(),
            targets: &[Some(FORMATO.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Una ciudad inventada, siempre la misma. Se mide de -1 a 1, con el 1 arriba.
pub fn ciudad(orilla: f32) -> Vec<Pieza> {
    let mut semilla = 7u32;
    let mut azar = move || {
        semilla = semilla.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (semilla >> 12) as f32 / (1 << 20) as f32
    };
    let suelo = 1.0 - 2.0 * orilla;
    let mut piezas = Vec::new();
    for _ in 0..90 {
        let brillo = 0.1 + azar() * 0.6;
        piezas.push(Pieza {
            centro: [azar() * 2.0 - 1.0, suelo + azar() * (1.0 - suelo)],
            mitad: [0.0022, 0.0039],
            color: [brillo, brillo, brillo],
            redonda: 1.0,
        });
    }
    piezas.push(Pieza {
        centro: [0.55, 0.72],
        mitad: [0.09, 0.16],
        color: [0.9, 0.85, 0.65],
        redonda: 1.0,
    });
    let mut x = -1.0;
    while x < 1.0 {
        let (ancho, alto) = (0.08 + azar() * 0.09, 0.2 + azar() * 0.6);
        let gris = 0.01 + azar() * 0.02;
        piezas.push(Pieza {
            centro: [x + ancho / 2.0, suelo + alto / 2.0],
            mitad: [ancho / 2.0, alto / 2.0],
            color: [gris, gris, gris * 1.8],
            redonda: 0.0,
        });
        let (columnas, filas) = ((ancho / 0.026) as i32, (alto / 0.075) as i32);
        for c in 0..columnas {
            for f in 0..filas {
                if azar() < 0.45 {
                    piezas.push(Pieza {
                        centro: [
                            x + (c as f32 + 0.5) * ancho / columnas as f32,
                            suelo + (f as f32 + 0.6) * alto / filas as f32,
                        ],
                        mitad: [0.006, 0.015],
                        color: [0.95, 0.55 + azar() * 0.25, 0.15],
                        redonda: 0.0,
                    });
                }
            }
        }
        x += ancho + 0.005;
    }
    piezas
}
