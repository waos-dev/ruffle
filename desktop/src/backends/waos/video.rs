//! Ruffle's video on WaOS: delegates to Ruffle's software video decoders.
//!
//! WaOS4 does not expose hardware H.264 decoding yet, so H.263, VP6, and ScreenVideo
//! decode via `SoftwareVideoBackend` and H.264 degrades cleanly through the same backend.

use ruffle_core::swf::{VideoCodec, VideoDeblocking};
use ruffle_render::backend::RenderBackend;
use ruffle_render::bitmap::BitmapInfo;
use ruffle_video::VideoStreamHandle;
use ruffle_video::backend::VideoBackend;
use ruffle_video::error::Error;
use ruffle_video::frame::{EncodedFrame, FrameDependency};
use ruffle_video_software::backend::SoftwareVideoBackend;

pub struct WaosVideoBackend {
    software: SoftwareVideoBackend,
}

impl WaosVideoBackend {
    pub fn new(_device: wgpu::Device) -> Self {
        WaosVideoBackend {
            software: SoftwareVideoBackend::new(),
        }
    }
}

impl VideoBackend for WaosVideoBackend {
    fn register_video_stream(
        &mut self,
        num_frames: u32,
        size: (u16, u16),
        codec: VideoCodec,
        filter: VideoDeblocking,
    ) -> Result<VideoStreamHandle, Error> {
        self.software
            .register_video_stream(num_frames, size, codec, filter)
    }

    fn configure_video_stream_decoder(
        &mut self,
        stream: VideoStreamHandle,
        configuration_data: &[u8],
    ) -> Result<(), Error> {
        self.software
            .configure_video_stream_decoder(stream, configuration_data)
    }

    fn preload_video_stream_frame(
        &mut self,
        stream: VideoStreamHandle,
        encoded_frame: EncodedFrame<'_>,
    ) -> Result<FrameDependency, Error> {
        self.software
            .preload_video_stream_frame(stream, encoded_frame)
    }

    fn decode_video_stream_frame(
        &mut self,
        stream: VideoStreamHandle,
        encoded_frame: EncodedFrame<'_>,
        renderer: &mut dyn RenderBackend,
    ) -> Result<BitmapInfo, Error> {
        self.software
            .decode_video_stream_frame(stream, encoded_frame, renderer)
    }
}
