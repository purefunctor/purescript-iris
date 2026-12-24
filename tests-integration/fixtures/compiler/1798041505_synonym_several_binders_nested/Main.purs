module Main where

data Pair a b = Pair a b
data Triple a b c = Triple a b c

type T f x y = forall a b. x -> y -> f a b

pair :: T (T Pair) Int Int
pair _ _ x y = Pair x y

type U g x y = forall b. b -> g x y b
type V g x y z = forall b. b -> g y z b

ordered :: U (V Triple) Int String
ordered x y = Triple "text" x y

swapped :: U (V Triple) Int String
swapped x y = Triple "text" y x
