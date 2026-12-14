pub struct Memory {
    segments: Vec<Option<Vec<u32>>>,
    available: Vec<u32>,
}

impl Memory {
    pub fn new(program: Vec<u32>) -> Result<Self, String> {
        let mut segments = Vec::new();
        segments.try_reserve(1).map_err(|e| e.to_string())?;
        segments.push(Some(program));
        Ok(Self { segments, available: Vec::new() })
    }

    fn segment(&self, id: u32) -> Result<&Vec<u32>, String> {
        match self.segments.get(id as usize) {
            Some(Some(segment)) => Ok(segment),
            _ => Err(format!("Segment {} is not mapped", id)),
        }
    }

    pub fn load(&self, id: u32, offset: u32) -> Result<u32, String> {
        let segment = self.segment(id)?;
        if offset as usize >= segment.len() {
            return Err("Invalid offset".to_string());
        }
        Ok(segment[offset as usize])
    }

    pub fn store(&mut self, id: u32, offset: u32, value: u32) -> Result<(), String> {
        let segment = match self.segments.get_mut(id as usize) {
            Some(Some(segment)) => segment,
            _ => return Err(format!("Segment {} is not mapped", id)),
        };
        if offset as usize >= segment.len() {
            return Err("Invalid offset".to_string());
        }
        segment[offset as usize] = value;
        Ok(())
    }

    pub fn map(&mut self, size: u32) -> Result<u32, String> {
        let mut segment = Vec::new();
        segment.try_reserve_exact(size as usize).map_err(|e| e.to_string())?;
        segment.resize(size as usize, 0);

        // Use an old segment number before adding to the vector
        if let Some(id) = self.available.pop() {
            self.segments[id as usize] = Some(segment);
            return Ok(id);
        }

        let id = u32::try_from(self.segments.len())
            .map_err(|_| "No segment identifiers left".to_string())?;
        self.segments.try_reserve(1).map_err(|e| e.to_string())?;
        self.segments.push(Some(segment));
        Ok(id)
    }

    pub fn unmap(&mut self, id: u32) -> Result<(), String> {
        if id == 0 {
            return Err("Cannot unmap segment zero".to_string());
        }
        self.segment(id)?;
        self.available.try_reserve(1).map_err(|e| e.to_string())?;
        self.segments[id as usize] = None;
        self.available.push(id);
        Ok(())
    }

    pub fn load_program(&mut self, id: u32) -> Result<(), String> {
        // If we're jumping within the same program there's nothing to copy
        if id == 0 {
            return Ok(());
        }
        let old = self.segment(id)?;
        let mut program = Vec::new();
        program.try_reserve_exact(old.len()).map_err(|e| e.to_string())?;
        program.extend_from_slice(old);
        self.segments[0] = Some(program);
        Ok(())
    }
}
