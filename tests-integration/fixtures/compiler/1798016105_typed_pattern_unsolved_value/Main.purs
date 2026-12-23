module Main where

data Box a = Box a

unsolved value = case Box value of
  (box :: forall a. Box a) -> 1

letPattern value =
  let (box :: forall a. Box a) = Box value
  in 1

guardPattern value
  | (box :: forall a. Box a) <- Box value = 1
