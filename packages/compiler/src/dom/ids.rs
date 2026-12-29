use crate::dom::element::AstDomTransform;
use crate::shared::utils::next_unique_local;

impl AstDomTransform<'_, '_> {
    pub(crate) fn next_element_id(&mut self) -> String {
        next_unique_local("_el", &mut self.element_index, &self.bindings)
    }

    /// Id for the child node at walk position `index` of the current parent:
    /// the id a preceding dynamic slot reserved for it as its insert marker,
    /// or a fresh one.
    pub(crate) fn child_element_id(&mut self, index: usize) -> String {
        if let Some(position) = self
            .reserved_child_ids
            .iter()
            .position(|(reserved_index, _)| *reserved_index == index)
        {
            return self.reserved_child_ids.remove(position).1;
        }
        self.next_element_id()
    }

    /// Reserves (or returns the already reserved) id of the child node at walk
    /// position `index`, for use as an insert marker before the node itself
    /// is lowered.
    pub(crate) fn reserve_child_id(&mut self, index: usize) -> String {
        if let Some((_, name)) = self
            .reserved_child_ids
            .iter()
            .find(|(reserved_index, _)| *reserved_index == index)
        {
            return name.clone();
        }
        let name = self.next_element_id();
        self.reserved_child_ids.push((index, name.clone()));
        name
    }

    pub(crate) fn next_ref_id(&mut self) -> String {
        next_unique_local("_ref", &mut self.ref_index, &self.bindings)
    }

    pub(crate) fn next_value_id(&mut self) -> String {
        next_unique_local("_v", &mut self.value_index, &self.bindings)
    }

    pub(crate) fn next_condition_id(&mut self) -> String {
        next_unique_local("_c", &mut self.condition_index, &self.bindings)
    }
}
