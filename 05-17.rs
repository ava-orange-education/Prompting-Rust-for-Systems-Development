// Associated types: one implementation per input/output pair
trait Transformer {
    type Input;
    type Output;

    fn transform(&self, input: Self::Input) -> Self::Output;
}

// Generic parameters: one implementation handles multiple input types
trait Transformer<In, Out> {
    fn transform(&self, input: In) -> Out;
}
