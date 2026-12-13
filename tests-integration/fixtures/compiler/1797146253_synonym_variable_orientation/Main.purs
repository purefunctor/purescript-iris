module Main where

type Identity a = a

data Box a = Box a

wrap :: forall a. a -> Box (Identity a)
wrap x = Box x

unbox :: forall b. Box b -> b
unbox (Box x) = x

result x = unbox (wrap x)

unwrap :: forall a. Box (Identity a) -> a
unwrap (Box x) = x

reverse x = unwrap (Box x)
