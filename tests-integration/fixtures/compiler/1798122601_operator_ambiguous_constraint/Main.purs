module Main where

class Name (a :: Type) where
  name :: String

instance Name Int where
  name = "int"

type Named = forall @a. Name a => String

useNamed :: Named -> Int -> String
useNamed named _ = named @Int

makeNamed :: Int -> Int -> Named
makeNamed _ _ = "named"

apply :: forall a b. (a -> b) -> a -> b
apply function value = function value

infixl 4 useNamed as !
infixr 5 apply as $
infixl 6 makeNamed as +

direct :: String
direct = 1 + 2 ! 1

inferred :: String
inferred = (\function -> function $ 1 ! 2) (makeNamed 1)
