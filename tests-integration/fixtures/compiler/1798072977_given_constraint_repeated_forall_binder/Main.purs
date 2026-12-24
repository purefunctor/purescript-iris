module Main where

data Box a = Box a

class C a where
  value :: Box a -> Int

wrap :: forall a. Box a -> Box (forall b. a -> b -> a)
wrap boxed = wrap boxed

type Keep r = forall a. a -> r -> a

synonym :: C (forall x. x -> (forall y. y -> Int -> y) -> x) => Box (Keep (Keep Int)) -> Int
synonym box = value box

synonymDifferent :: C (forall x. x -> (forall (y :: Type). x -> Int -> x) -> x) => Box (Keep (Keep Int)) -> Int
synonymDifferent box = value box

instantiated
  :: C (forall c. (forall d. Int -> d -> Int) -> c -> (forall d. Int -> d -> Int))
  => Int
instantiated = value (wrap (wrap (Box 1)))

instantiatedDifferent
  :: C (forall c. (forall (d :: Type). Int -> c -> Int) -> c -> (forall (d :: Type). Int -> c -> Int))
  => Int
instantiatedDifferent = value (wrap (wrap (Box 1)))
