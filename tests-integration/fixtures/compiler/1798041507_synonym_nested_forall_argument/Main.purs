module Main where

data Box a = Box a

type T f x = forall b. x -> f b

identity :: T (T Box) (forall b. b -> b)
identity _ x = Box x

boxes :: T (T Box) (T Box Int)
boxes _ x = Box x

applied :: T (T Box) (forall b. b -> b) -> Box Int
applied f = f (\x -> x) "text"
