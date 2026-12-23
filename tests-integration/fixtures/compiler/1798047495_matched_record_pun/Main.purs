module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

make :: forall a. Int -> { box :: Box (a -> a), size :: Int }
make size = { box: Box (\x -> x), size }

makeCell :: forall a. Int -> { box :: Box (a -> a), cell :: Cell a }
makeCell _ = { box: Box (\x -> x), cell: Cell }

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

valid = case make 1 of
  { box, size } -> Tuple (useIdentity box) (case box of _ -> size)

escaping = case makeCell 1 of
  { box, cell } -> Tuple (useIdentity box) (case box of _ -> cell)
