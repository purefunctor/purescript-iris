module Main where

discardLeft :: (Partial => Int -> Int) -> Int -> Int
discardLeft _ value = value

discardForall :: (forall a. Partial => a -> Int) -> Int -> Int
discardForall _ value = value

choose :: forall a. (a -> Int) -> (Int -> Int) -> a -> Int
choose function _ = function

infixl 5 discardLeft as |>
infixl 5 discardForall as ||>
infixl 6 choose as <+>

bind :: (Partial => Int) -> (Int -> Partial => Int) -> Int
bind _ _ = 5

map :: (Int -> Int -> Int) -> (Partial => Int) -> (Int -> Int)
map function _ = function 1

apply :: (Partial => Int -> Int) -> (Partial => Int) -> Int
apply _ _ = 6

infix_ :: Int
infix_ = (\value -> case value of 1 -> 2) `discardLeft` 1

operator :: Int
operator = (\value -> case value of 1 -> 2) |> 2

operatorBranch :: Int
operatorBranch = (\_ -> 3) <+> (\value -> case value of 1 -> 2) ||> 3

doBlock :: Int
doBlock = do
  first <- case 1 of
    1 -> 2
  second <- case first of
    1 -> 2
  case second of
    1 -> 2

adoBlock :: Int
adoBlock = ado
  first <- case 1 of
    1 -> 2
  second <- case 1 of
    1 -> 2
  in case first of
    1 -> second

infixUnsigned = (\value -> case value of 1 -> 2) `discardLeft` 4

doUnsigned = do
  first <- case 1 of
    1 -> 2
  first

adoUnsigned = ado
  first <- case 1 of
    1 -> 2
  second <- 3
  in second
