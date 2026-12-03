import Batteries
open Std

def main : IO Unit := do
  let s <- IO.FS.readFile "input.txt"
  let nums := (s.lines.map (·.toInt!)).toList
  let counts := HashMap.ofListWith (nums.map (·, 1)) (· + ·)
  let top3 := counts.toList.mergeSort (·.2 > ·.2) |> (·.take 3) |> (·.map (·.1))
  IO.println $ "part 1: " ++ (repr top3.prod)
  let bottom3 := counts.toList.mergeSort (·.2 < ·.2) |> (·.take 3) |> (·.map (·.1))
  IO.println $ "part 2: " ++ (repr bottom3.prod)
