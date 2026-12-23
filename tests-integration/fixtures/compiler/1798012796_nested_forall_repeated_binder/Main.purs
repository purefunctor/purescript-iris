module Main where

data Box a = Box a

wrap :: forall a. Box a -> Box (forall b. a -> b -> a)
wrap boxed = wrap boxed

unwrap :: forall a. Box a -> a
unwrap (Box a) = a

twice = wrap (wrap (Box 1))

renamed :: Box (forall c. (forall d. Int -> d -> Int) -> c -> (forall d. Int -> d -> Int))
renamed = twice

polymorphic :: forall b. Int -> b -> Int
polymorphic x _ = x

monomorphic :: Int -> String -> Int
monomorphic x _ = x

accepted = unwrap twice polymorphic "s"
rejected = unwrap twice monomorphic "s"
