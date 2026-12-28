Imports System.Globalization
Imports RiceMath.AstroObs

' Plain program, no test package. Arguments: the native results file, the measured reference file and the page.
Module Program
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Private Sub Check(ok As Boolean, text As String)
        If Not ok Then Throw New InvalidOperationException("check failed: " & text)
    End Sub

    Function Main(args As String()) As Integer
        Try
            If args.Length <> 3 Then
                Console.Error.WriteLine("usage: tests <native results> <measured reference> <page>")
                Return 2
            End If
            NativeReplay(args(0))
            MeasuredReplay(args(1))
            RejectedInput()
            PageNames(args(2))
            Console.WriteLine("vb tests: all passed")
            Return 0
        Catch ex As Exception
            Console.Error.WriteLine("vb tests: FAILED: " & ex.ToString())
            Return 1
        End Try
    End Function

    ' Given native outcomes of the C library, when Visual Basic calls the function, then the bits agree.
    Private Sub NativeReplay(path As String)
        Dim source As String = IO.File.ReadAllText("wasm/src/lib.rs")
        Dim registry As String = source.Split({"pub const FUNCTION_NAMES:"}, 2, StringSplitOptions.None)(1).Split({"];"}, 2, StringSplitOptions.None)(0)
        Dim names As New List(Of String)
        For Each m As Text.RegularExpressions.Match In Text.RegularExpressions.Regex.Matches(registry, """([a-z_0-9]+)""")
            names.Add(m.Groups(1).Value)
        Next
        Dim seen As New HashSet(Of String)
        Dim rows As Integer = 0
        For Each line As String In IO.File.ReadAllLines(path)
            If line.StartsWith("END", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            Dim name As String = names(Integer.Parse(c(2), Inv))
            Dim isSingle As Boolean = c(1) = "f32"
            Dim status As Integer = Integer.Parse(c(6), Inv)
            Dim args As Double() = If(c(4) = "-", New Double() {}, c(4).Split(","c).Select(Function(h) BitConverter.UInt64BitsToDouble(Convert.ToUInt64(h, 16))).ToArray())
            Dim bits As String() = c(5).Split(","c)
            Dim values As Double() = Nothing
            Try
                values = Call1(name, args, isSingle)
                If values Is Nothing Then Continue For
                Check(status = 0, "expected native error: " & line)
                Check(values.Length = bits.Length, line)
                For i As Integer = 0 To values.Length - 1
                    Check(BitConverter.DoubleToUInt64Bits(values(i)) = Convert.ToUInt64(bits(i), 16), "bits: " & line)
                Next
            Catch e As AstroObsException
                Check(status <> 0 AndAlso e.Kind = AstroObsLib.ErrorKind(status), "kind: " & line)
                Check(e.Argument = (status \ 256) - 1, "argument: " & line)
                Check((If(e.Field.Length = 0, "-", e.Field)) = c(7), "field: " & line)
            End Try
            seen.Add(name & c(1))
            rows += 1
        Next
        Check(seen.Contains("airmass_sphericalf64") AndAlso seen.Contains("airmass_sphericalf32"), "numbers and Single")
        Check(seen.Contains("magnitude_totalf64") AndAlso seen.Contains("langley_fitf64"), "array and record")
        Console.WriteLine("native replay: " & rows & " rows, equal bits")
    End Sub

    ' One function of each form; Nothing means that this test does not call the function.
    Private Function Call1(name As String, a As Double(), isSingle As Boolean) As Double()
        Select Case name
            Case "airmass_spherical"
                If isSingle Then
                    Return {CDbl(AstroObsLib.AirmassSpherical(CSng(a(0)), CSng(a(1))))}
                End If
                Return {AstroObsLib.AirmassSpherical(a(0), a(1))}
            Case "magnitude_total"
                If isSingle Then Return Nothing
                Return {AstroObsLib.MagnitudeTotal(a)}
            Case "langley_fit"
                If isSingle Then Return Nothing
                Dim h As Integer = CInt(a(0))
                Dim fit As LineFit = AstroObsLib.LangleyFit(a.Skip(1).Take(h).ToArray(), a.Skip(1 + h).ToArray())
                Return {fit.Slope, fit.Intercept}
            Case Else
                Return Nothing
        End Select
    End Function

    ' Given the reference table, when the measured form is called with exact inputs, then the gradient agrees.
    Private Sub MeasuredReplay(path As String)
        Dim rows As Integer = 0
        For Each line As String In IO.File.ReadLines(path)
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(0) <> "airmass_spherical" Then Continue For
            Dim v0 As Double = Double.Parse(c(2), Inv)
            Dim v1 As Double = Double.Parse(c(3), Inv)
            Dim result As MeasuredResult = AstroObsLib.AirmassSpherical(Measured.Exact(v0), Measured.Exact(v1))
            Check(BitConverter.DoubleToInt64Bits(result.Value) = BitConverter.DoubleToInt64Bits(AstroObsLib.AirmassSpherical(v0, v1)), "value bits")
            Check(result.StdDev = 0.0, "std dev of exact inputs")
            For i As Integer = 0 To 1
                Dim g As Double = Double.Parse(c(10 + i), Inv)
                Check(Math.Abs(result.Gradient(i) - g) <= 1.0E-9 * Math.Abs(g) + Math.Max(1.0E-30, 1.0E-14 * Math.Abs(g)), "gradient " & i)
            Next
            rows += 1
        Next
        Check(rows > 0, "no reference row for airmass_spherical")
        Dim r As MeasuredResult = AstroObsLib.AirmassSpherical(New Measured(1.2, 0.01), Measured.Exact(758.0))
        Check(r.StdDev > 0.0, "standard deviation")
        Dim edge As MeasuredResult = AstroObsLib.AirmassPlaneParallel(New Measured(0.0, 0.01))
        Check(edge.Warnings(0).Kind = "near_limit", "near_limit warning")
        Console.WriteLine("measured replay: " & rows & " rows")
    End Sub

    ' Given the page, when each function name of its headings is looked up, then the assembly has a public static method of that name.
    Private Sub PageNames(path As String)
        Dim methods As New HashSet(Of String)(GetType(AstroObsLib).GetMethods(Reflection.BindingFlags.Public Or Reflection.BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        Dim inReference As Boolean = False
        For Each line As String In IO.File.ReadAllLines(path)
            If line.StartsWith("## ", StringComparison.Ordinal) Then inReference = line = "## Functions"
            If inReference AndAlso line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim()
                Check(methods.Contains(name), "the page names a function that the assembly lacks: " & name)
                count += 1
            End If
        Next
        Check(count > 50, "the page names too few functions: " & count)
        Console.WriteLine("page names: " & count & " functions exist")
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub RejectedInput()
        Dim caught As Boolean = False
        Try
            AstroObsLib.AirmassPlaneParallel(-1.0)
        Catch e As AstroObsException
            caught = True
            Check(e.Kind = AstroObsErrorKind.InvalidInput AndAlso e.Field = "zenith" AndAlso e.Argument = 0, e.Message)
        End Try
        Check(caught, "no exception")
        Check(AstroObsLib.AirmassPlaneParallel(0.0) = 1.0, "no recovery after an error")
        Console.WriteLine("errors: kind and field")
    End Sub
End Module
