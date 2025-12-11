use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator};
use rayon::iter::ParallelIterator;
use crate::{Color};
use arc_swap::ArcSwap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use glam::Vec2;
use rayon::iter::IntoParallelRefIterator;
use rayon::prelude::ParallelSliceMut;

// HIGH 32 bits: depth as f32, LOW 32 bits: color as RGBA u32
#[repr(transparent)]
pub struct AtomicPixel(AtomicU64);

impl AtomicPixel {
    const CLEAR_DEPTH: f32 = f32::INFINITY;
    const CLEAR_COLOR: u32 = 0x000000FF; // Black with full alpha

    #[inline]
    pub fn new() -> Self {
        Self(
            AtomicU64::new(Self::pack(Self::CLEAR_DEPTH, Self::CLEAR_COLOR)),
        )
    }

    #[inline]
    fn pack(depth: f32, color: u32) -> u64 {
        ((depth. to_bits() as u64) << 32) | (color as u64)
    }

    #[inline]
    fn unpack(value: u64) -> (f32, u32) {
        let depth = f32::from_bits((value >> 32) as u32);
        let color = value as u32;
        (depth, color)
    }

    #[inline]
    pub fn clear(&self) {
        self.0. store(
            Self::pack(Self::CLEAR_DEPTH, Self::CLEAR_COLOR),
            Ordering::Relaxed,
        );
    }

    #[inline]
    pub fn clear_with(&self, depth: f32, color: u32) {
        self.0.store(Self::pack(depth, color), Ordering::Relaxed);
    }

    #[inline]
    pub fn test_and_set(&self, depth: f32, color: u32) -> bool {
        let new_value = Self::pack(depth, color);
        let mut current = self.0.load(Ordering::Relaxed);

        loop {
            let (current_depth, _) = Self::unpack(current);

            if depth >= current_depth {
                return false;
            }

            match self.0.compare_exchange_weak(
                current,
                new_value,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(actual) => current = actual,
            }
        }
    }

    #[inline]
    pub fn test_and_apply(&self, depth: f32, color: u32) -> bool {
        let mut current = self.0.load(Ordering::Relaxed);

        loop {
            let (current_depth, current_color) = Self::unpack(current);

            if depth >= current_depth {
                return false;
            }

            // Extract RGBA components from new color (packed as RGBA)
            let src_r = ((color >> 24) & 0xFF) as f32;
            let src_g = ((color >> 16) & 0xFF) as f32;
            let src_b = ((color >> 8) & 0xFF) as f32;
            let src_a = (color & 0xFF) as f32 / 255.0;

            // Extract RGBA components from current color
            let dst_r = ((current_color >> 24) & 0xFF) as f32;
            let dst_g = ((current_color >> 16) & 0xFF) as f32;
            let dst_b = ((current_color >> 8) & 0xFF) as f32;
            let dst_a = (current_color & 0xFF) as f32 / 255.0;

            // Alpha blending: out = src * src_a + dst * (1 - src_a)
            let inv_src_a = 1.0 - src_a;
            let out_r = (src_r * src_a + dst_r * inv_src_a) as u8;
            let out_g = (src_g * src_a + dst_g * inv_src_a) as u8;
            let out_b = (src_b * src_a + dst_b * inv_src_a) as u8;
            let out_a = ((src_a + dst_a * inv_src_a) * 255.0) as u8;

            // Pack blended color
            let blended_color = ((out_r as u32) << 24)
                | ((out_g as u32) << 16)
                | ((out_b as u32) << 8)
                | (out_a as u32);

            let new_value = Self::pack(depth, blended_color);

            match self.0.compare_exchange_weak(
                current,
                new_value,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return true,
                Err(actual) => current = actual,
            }
        }
    }

    #[inline]
    pub fn get_color(&self) -> u32 {
        self.0.load(Ordering::Relaxed) as u32
    }

    #[inline]
    pub fn get_depth(&self) -> f32 {
        let value = self.0.load(Ordering::Relaxed);
        f32::from_bits((value >> 32) as u32)
    }
}

pub struct AtomicFrameBuffer {
    pixels: Vec<AtomicPixel>,
    dimensions: Vec2,
}

impl AtomicFrameBuffer {
    pub fn new(dimensions: Vec2) -> Self {
        let Vec2 { x: width, y: height } = dimensions;
        let size = width * height;
        let pixels = (0..(size as usize))
            .map(|_| AtomicPixel::new())
            .collect::<Vec<_>>();

        Self { pixels, dimensions }
    }

    pub fn clear(&self) {
        self.pixels.par_iter().for_each(|pixel| pixel.clear());
    }

    pub fn clear_with(&self, depth: f32, color: u32) {
        self.pixels.par_iter().for_each(|pixel| pixel.clear_with(depth, color));
    }

    pub fn resize(&mut self, dimensions: Vec2) {
        let Vec2 { x: width, y: height } = dimensions;

        let new_size = (width * height) as usize;
        let old_size = self.pixels.len();

        self.dimensions = dimensions;

        if new_size > old_size {
            // Need more pixels - extend
            self.pixels.resize_with(new_size, AtomicPixel::new);
        } else if new_size < old_size {
            // Need fewer pixels - truncate
            self.pixels. truncate(new_size);
        }

        // Clear all pixels
        self.clear();
    }

    /// Resize the framebuffer with specific clear values
    pub fn resize_with(&mut self, dimensions: Vec2, depth: f32, color: u32) {
        let Vec2 { x: width, y: height } = dimensions;

        let new_size = (width * height) as usize;
        let old_size = self.pixels.len();

        self.dimensions = dimensions;

        if new_size > old_size {
            self.pixels.resize_with(new_size, AtomicPixel::new);
        } else if new_size < old_size {
            self.pixels.truncate(new_size);
        }

        self.clear_with(depth, color);
    }

    /// Resize only if dimensions have changed, clearing content
    /// Returns true if resize occurred
    pub fn resize_if_needed(&mut self, dimensions: Vec2) -> bool {
        let Vec2 { x: curr_width, y: curr_height } = self.dimensions;
        let Vec2 { x: width, y: height } = dimensions;

        if curr_width != width || curr_height != height {
            self.resize(dimensions);
            true
        } else {
            false
        }
    }

    /// Resize only if dimensions have changed, with specific clear values
    /// Returns true if resize occurred
    pub fn resize_if_needed_with(
        &mut self,
        dimensions: Vec2,
        depth: f32,
        color: u32,
    ) -> bool {
        let Vec2 { x: curr_width, y: curr_height } = self.dimensions;
        let Vec2 { x: width, y: height } = dimensions;

        if curr_width != width || curr_height != height {
            self.resize_with(dimensions, depth, color);
            true
        } else {
            false
        }
    }

    /// Resize and clear, or just clear if dimensions haven't changed
    pub fn resize_and_clear(&mut self, dimensions: Vec2) {
        let Vec2 { x: curr_width, y: curr_height } = self.dimensions;
        let Vec2 { x: width, y: height } = dimensions;

        if curr_width != width || curr_height != height {
            self.resize(dimensions);
        } else {
            self.clear();
        }
    }

    /// Resize and clear with specific values, or just clear if dimensions haven't changed
    pub fn resize_and_clear_with(&mut self, dimensions: Vec2, depth: f32, color: u32) {
        let Vec2 { x: curr_width, y: curr_height } = self.dimensions;
        let Vec2 { x: width, y: height } = dimensions;

        if curr_width != width || curr_height != height {
            self.resize_with(dimensions, depth, color);
        } else {
            self.clear_with(depth, color);
        }
    }

    /// Reserve capacity for potential future resizes
    pub fn reserve(&mut self, dimensions: Vec2) {
        let Vec2 { x: width, y: height } = dimensions;

        let new_size = (width * height) as usize;
        if new_size > self.pixels.capacity() {
            self.pixels.reserve(new_size - self.pixels.len());
        }
    }

    /// Shrink internal storage to fit current dimensions
    pub fn shrink_to_fit(&mut self) {
        self. pixels.shrink_to_fit();
    }

    #[inline]
    fn index(&self, x: usize, y: usize) -> usize {
        let Vec2 { x: width, y: height } = self.dimensions;
        debug_assert!(x < width as usize && y < height as usize);
        y * width as usize + x
    }

    #[inline]
    pub fn test_and_set(&self, x: usize, y: usize, depth: f32, color: Color) -> bool {
        self.pixels[self.index(x, y)].test_and_set(depth, color.to_u32())
    }

    #[inline]
    pub fn test_and_apply(&self, x: usize, y: usize, depth: f32, color: Color) -> bool {
        self.pixels[self.index(x, y)].test_and_apply(depth, color. to_u32())
    }

    #[inline]
    pub fn get_color(&self, x: usize, y: usize) -> Color {
        self.pixels[self.index(x, y)].get_color().into()
    }

    #[inline]
    pub fn get_depth(&self, x: usize, y: usize) -> f32 {
        self. pixels[self.index(x, y)].get_depth()
    }

    // =========================================================================
    // COLOR BUFFER EXTRACTION METHODS
    // =========================================================================

    /// Get color buffer as Vec<u8> (RGBA format)
    pub fn color_buffer_rgba(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self.pixels.len() * 4];
        self.copy_to_rgba(&mut buffer);
        buffer
    }

    /// Get color buffer as Vec<u8> (BGRA format - common for display APIs)
    pub fn color_buffer_bgra(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self. pixels.len() * 4];
        self.copy_to_bgra(&mut buffer);
        buffer
    }

    /// Get color buffer as Vec<u8> (RGB format - no alpha)
    pub fn color_buffer_rgb(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; self. pixels.len() * 3];
        self.copy_to_rgb(&mut buffer);
        buffer
    }

    /// Get color buffer as Vec<u32> (packed RGBA)
    pub fn color_buffer_u32(&self) -> Vec<u32> {
        self.pixels
            . par_iter()
            .map(|pixel| pixel.get_color())
            .collect()
    }

    /// Copy colors to existing RGBA slice (avoids allocation)
    pub fn copy_to_rgba(&self, dest: &mut [u8]) {
        debug_assert!(dest. len() >= self. pixels.len() * 4);

        dest. par_chunks_mut(4)
            .enumerate()
            .for_each(|(i, chunk)| {
                let color = self.pixels[i].get_color();
                chunk[0] = (color >> 24) as u8; // R
                chunk[1] = (color >> 16) as u8; // G
                chunk[2] = (color >> 8) as u8;  // B
                chunk[3] = color as u8;          // A
            });
    }

    /// Copy colors to existing BGRA slice (avoids allocation)
    pub fn copy_to_bgra(&self, dest: &mut [u8]) {
        debug_assert!(dest.len() >= self.pixels.len() * 4);

        dest.par_chunks_mut(4)
            .enumerate()
            .for_each(|(i, chunk)| {
                let color = self. pixels[i].get_color();
                chunk[0] = (color >> 8) as u8;  // B
                chunk[1] = (color >> 16) as u8; // G
                chunk[2] = (color >> 24) as u8; // R
                chunk[3] = color as u8;          // A
            });
    }

    /// Copy colors to existing RGB slice (avoids allocation)
    pub fn copy_to_rgb(&self, dest: &mut [u8]) {
        debug_assert!(dest.len() >= self.pixels.len() * 3);

        dest.par_chunks_mut(3)
            .enumerate()
            .for_each(|(i, chunk)| {
                let color = self.pixels[i].get_color();
                chunk[0] = (color >> 24) as u8; // R
                chunk[1] = (color >> 16) as u8; // G
                chunk[2] = (color >> 8) as u8;  // B
            });
    }

    /// Copy colors to existing u32 slice (avoids allocation)
    pub fn copy_to_u32(&self, dest: &mut [u32]) {
        debug_assert!(dest. len() >= self. pixels.len());

        dest.par_iter_mut()
            .enumerate()
            .for_each(|(i, pixel)| {
                *pixel = self.pixels[i].get_color();
            });
    }

    /// Get depth buffer as Vec<f32>
    pub fn depth_buffer(&self) -> Vec<f32> {
        self.pixels
            . par_iter()
            .map(|pixel| pixel.get_depth())
            . collect()
    }

    /// Copy depths to existing slice (avoids allocation)
    pub fn copy_depth_to(&self, dest: &mut [f32]) {
        debug_assert!(dest.len() >= self.pixels.len());

        dest. par_iter_mut()
            .enumerate()
            .for_each(|(i, depth)| {
                *depth = self. pixels[i].get_depth();
            });
    }

    // =========================================================================
    // REUSABLE BUFFER HELPER
    // =========================================================================

    /// Copy to a reusable buffer, resizing if necessary
    pub fn copy_to_rgba_reusable(&self, buffer: &mut Vec<u8>) {
        let required_size = self.pixels.len() * 4;
        buffer.resize(required_size, 0);
        self.copy_to_rgba(buffer);
    }

    pub fn copy_to_bgra_reusable(&self, buffer: &mut Vec<u8>) {
        let required_size = self.pixels. len() * 4;
        buffer. resize(required_size, 0);
        self.copy_to_bgra(buffer);
    }

    pub fn copy_to_rgb_reusable(&self, buffer: &mut Vec<u8>) {
        let required_size = self. pixels.len() * 3;
        buffer.resize(required_size, 0);
        self. copy_to_rgb(buffer);
    }

    pub fn iter_rgba(&self) -> impl Iterator<Item = u8> {
        self.pixels.iter().flat_map(|pixel| pixel.get_color().to_be_bytes())
    }
}

