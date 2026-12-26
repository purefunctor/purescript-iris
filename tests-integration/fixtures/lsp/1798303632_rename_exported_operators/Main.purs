module Main ((<?>), type (<?>)) where
--            ?/          ?/

first a _ = a

infix 5 first as <?>
--               ?

data Pair a b = Pair a b

infixr 5 type Pair as <?>

example :: Int <?> Int
example = Pair (1 <?> 2) 3
