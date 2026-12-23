module Main where

data Box a = Box a

class Arrow a where
  arrow :: a -> Int

instance Arrow (a -> b) where
  arrow _ = 1

identity :: forall a. a -> a
identity x = x

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

make :: forall a. Int -> Box (a -> a)
make _ = Box (\x -> x)

makeArrow :: forall a. Arrow (a -> a) => Int -> Box (a -> a)
makeArrow _ = Box (\x -> x)

makeLate :: forall a. Int -> (forall b. Arrow (a -> b) => b -> Box (a -> a))
makeLate _ _ = Box (\x -> x)

validConstraint = case makeArrow 1 of
  box -> useIdentity box

validAnnotation = case make 1 of
  (box :: Box _) -> useIdentity (identity box)

validSecondScrutinee = case 1, make 1 of
  _, box -> useIdentity box

escapingPartialApplication = case makeLate 1 2 of
  box -> useIdentity box
