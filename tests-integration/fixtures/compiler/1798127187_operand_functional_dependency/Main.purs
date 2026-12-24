module Main where

class Convert a b | a -> b where
  convert :: a -> b

instance Convert Int String where
  convert _ = "converted"

class Render a where
  render :: a -> String

instance Render String where
  render value = value

type Converter = forall b. Convert Int b => b -> String

makeConverter :: String -> Int -> Converter
makeConverter prefix _ _ = prefix

useConverter :: Converter -> Int -> String
useConverter converter _ = converter (convert 1)

infixl 4 useConverter as !
infixl 6 makeConverter as +

infix_ :: String
infix_ = makeConverter (render (convert 1)) 2 `useConverter` 3

operator :: String
operator = render (convert 1) + 2 ! 3

bind :: Converter -> (Int -> String) -> String
bind converter _ = converter (convert 1)

map :: (Int -> String) -> Converter -> String
map _ converter = converter (convert 1)

bound :: String
bound = do
  _ <- makeConverter (render (convert 1)) 2
  "unused"

mapped :: String
mapped = ado
  _ <- makeConverter (render (convert 1)) 2
  in "unused"

type Scoped = forall (region :: Type). Converter

useScoped :: Scoped -> Int -> String
useScoped converter _ = converter (convert 1)

scoped :: Int -> String
scoped _ = makeConverter (render (convert 1)) 2 `useScoped` 3
