module Guards where

select :: forall a b. (a -> Boolean) -> (a -> b) -> (a -> b) -> a -> b
select test yes no input = case input of
  value | test value -> yes value
  _ -> no input
