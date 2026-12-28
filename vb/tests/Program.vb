Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Conjunction

' A console test program: exit code 0 when every test passes, 1 otherwise. No test package is used.
' Each test calls one form of the C# class from Visual Basic and compares with the data that the C# tests replay.
Module Program
    Private failures As New List(Of String)()
    Private root As String = ""

    Private Sub Test(name As String, body As Action)
        Try
            body()
            Console.WriteLine("ok   " & name)
        Catch e As Exception
            failures.Add(name & ": " & e.Message)
            Console.WriteLine("FAIL " & name & ": " & e.Message)
        End Try
    End Sub

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Throw New InvalidOperationException(what)
        End If
    End Sub

    Private Function Number(text As String) As Double
        Select Case text
            Case "inf", "+inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case "nan"
                Return Double.NaN
            Case Else
                Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir <> ""
            If File.Exists(Path.Combine(dir, "Cargo.toml")) AndAlso Directory.Exists(Path.Combine(dir, "vb")) Then
                Return dir
            End If
            Dim parent As DirectoryInfo = Directory.GetParent(dir)
            If parent Is Nothing Then
                Exit While
            End If
            dir = parent.FullName
        End While
        Throw New InvalidOperationException("the repository root was not found")
    End Function

    ' The rows of one function of a fixture table: the dictionary has the columns of the header line.
    Private Function Rows(tablePath As String, [function] As String) As List(Of Dictionary(Of String, String))
        Dim result As New List(Of Dictionary(Of String, String))()
        Dim header As String() = Nothing
        For Each line As String In File.ReadAllLines(tablePath)
            If line.Length = 0 OrElse line.StartsWith("#"c) Then
                Continue For
            End If
            Dim cells As String() = line.Split(ControlChars.Tab)
            If header Is Nothing Then
                header = cells
            ElseIf cells(0) = [function] Then
                Dim row As New Dictionary(Of String, String)()
                For i As Integer = 0 To header.Length - 1
                    row(header(i)) = cells(i)
                Next
                result.Add(row)
            End If
        Next
        Return result
    End Function

    Private Function Numbers(text As String) As Double()
        Return text.Split(" "c).Select(AddressOf Number).ToArray()
    End Function

    ' Route O of the C# tests: |y - o| <= k * eps * scale.
    Private Sub Within(y As Double, row As Dictionary(Of String, String), eps As Double, at As String)
        Dim o As Double = Number(row("o"))
        Dim bound As Double = Number(row("k")) * eps * Number(row("scale"))
        Check(Math.Abs(y - o) <= bound, at & ": got " & y.ToString("R", CultureInfo.InvariantCulture) & ", oracle " & row("o"))
    End Sub

    Private Sub Near(got As Double, want As Double, what As String)
        Dim tol As Double = 0.000000001 * Math.Abs(want) + If(want = 0, 1.0E-300, 0.0)
        Check(Math.Abs(got - want) <= tol, what & ": got " & got.ToString("R", CultureInfo.InvariantCulture) & ", want " & want.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Function Plane(a As Double()) As Encounter
        Return New Encounter(a(0), a(1), a(2), a(3), a(4))
    End Function

    Private Function PlaneF32(a As Double()) As EncounterF32
        Return New EncounterF32(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)), CSng(a(4)))
    End Function

    Private Function Measure(values As Double(), sd As Double(), first As Integer) As Measured
        Return New Measured(values(first), sd(first))
    End Function

    Private Sub NumbersOnly()
        Dim table As List(Of Dictionary(Of String, String)) = Rows(Path.Combine(root, "tests", "fixtures", "values.tsv"), "normal_interval")
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In table
            If row("error") <> "-" Then
                Continue For
            End If
            Dim a As Double() = Numbers(row("args"))
            Within(Conjunction.NormalInterval(a(0), a(1)), row, Math.Pow(2, -52), "normal_interval " & row("args"))
            count += 1
        Next
        Check(count > 5, "rows " & count)
    End Sub

    Private Sub SingleForm()
        Dim table As List(Of Dictionary(Of String, String)) = Rows(Path.Combine(root, "tests", "fixtures", "values_f32.tsv"), "normal_interval")
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In table
            If row("error") <> "-" Then
                Continue For
            End If
            Dim a As Double() = Numbers(row("args"))
            Dim y As Single = Conjunction.NormalInterval(CSng(a(0)), CSng(a(1)))
            Within(CDbl(y), row, Math.Pow(2, -23), "normal_interval f32 " & row("args"))
            count += 1
        Next
        Check(count > 5, "rows " & count)
    End Sub

    Private Sub StructureForm()
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In Rows(Path.Combine(root, "tests", "fixtures", "values.tsv"), "pc_foster")
            If row("error") <> "-" Then
                Continue For
            End If
            Dim a As Double() = Numbers(row("args"))
            Within(Conjunction.PcFoster(Plane(a), a(5)), row, Math.Pow(2, -52), "pc_foster " & row("args"))
            count += 1
        Next
        Check(count > 5, "rows " & count)
        Dim narrow As Single = Conjunction.PcFoster(PlaneF32(New Double() {0.5, 0, 1, 0, 1}), 0.3F)
        Check(narrow > 0.0F AndAlso narrow < 1.0F, "single result")
    End Sub

    Private Sub ArrayForm()
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In UncertainRows("pc_foster_propagate")
            Dim v As Double() = Numbers(row("values"))
            Dim s As Double() = Numbers(row("std_dev"))
            Dim corr As Double() = Nothing
            If row("variant") = "linked" Then
                corr = Enumerable.Repeat(1.0, v.Length * v.Length).ToArray()
            End If
            Dim result As MeasuredResult = Conjunction.PcFosterPropagate(v, s, corr)
            Near(result.Value, Number(row("value")), "propagate " & row("variant") & " value")
            Near(result.StdDev, Number(row("output_std_dev")), "propagate " & row("variant") & " std_dev")
            count += 1
        Next
        Check(count > 0, "no rows")
    End Sub

    Private Function UncertainRows(name As String) As List(Of Dictionary(Of String, String))
        Dim columns As String() = {"function", "variant", "values", "std_dev", "gradient", "output_std_dev", "value"}
        Dim result As New List(Of Dictionary(Of String, String))()
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.Length = 0 OrElse line.StartsWith("#"c) Then
                Continue For
            End If
            Dim cells As String() = line.Split(ControlChars.Tab)
            If cells(0) = name Then
                Dim row As New Dictionary(Of String, String)()
                For i As Integer = 0 To columns.Length - 1
                    row(columns(i)) = cells(i)
                Next
                result.Add(row)
            End If
        Next
        Return result
    End Function

    Private Sub MeasuredForm()
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In UncertainRows("pc_foster_u")
            Dim v As Double() = Numbers(row("values"))
            Dim s As Double() = Numbers(row("std_dev"))
            Dim e As New MeasuredEncounter(Measure(v, s, 0), Measure(v, s, 1), Measure(v, s, 2), Measure(v, s, 3), Measure(v, s, 4))
            Dim result As MeasuredResult = Conjunction.PcFoster(e, Measure(v, s, 5))
            Near(result.Value, Number(row("value")), "measured value")
            Near(result.StdDev, Number(row("output_std_dev")), "measured std_dev")
            Dim g As Double() = Numbers(row("gradient"))
            For j As Integer = 0 To g.Length - 1
                Near(result.Gradient(j), g(j), "measured gradient " & j.ToString(CultureInfo.InvariantCulture))
            Next
            count += 1
        Next
        Check(count > 0, "no rows")
    End Sub

    Private Sub Rejected()
        Dim count As Integer = 0
        For Each row As Dictionary(Of String, String) In Rows(Path.Combine(root, "tests", "fixtures", "values.tsv"), "pc_foster")
            If Not row("error").StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim a As Double() = Numbers(row("args"))
            Dim raised As ConjunctionException = Nothing
            Try
                Conjunction.PcFoster(Plane(a), a(5))
            Catch e As ConjunctionException
                raised = e
            End Try
            Check(raised IsNot Nothing, "no exception for " & row("args"))
            Check(raised.Kind = ErrorKind.InvalidInput, "kind " & raised.Kind.ToString())
            Check(raised.Field = row("error").Substring("InvalidInput:".Length), "field " & raised.Field)
            count += 1
        Next
        Check(count > 0, "no rows")
        Dim bad As ConjunctionException = Nothing
        Try
            Conjunction.NormalInterval(2.0, 1.0)
        Catch e As ConjunctionException
            bad = e
        End Try
        Check(bad IsNot Nothing AndAlso bad.Kind = ErrorKind.InvalidInput AndAlso bad.Field = "hi", "interval error")
    End Sub

    ' Each function name of the page (a ### header and a table line) is a method of the assembly.
    Private Sub PageNames()
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)(GetType(Conjunction).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\s*$", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
            count += 1
        Next
        For Each m As Match In Regex.Matches(text, "^\| `(\w+)` \|", RegexOptions.Multiline)
            Check(methods.Contains(m.Groups(1).Value), "the table names " & m.Groups(1).Value & ", the assembly has no such method")
            count += 1
        Next
        Check(count >= 20, "names " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    Function Main(args As String()) As Integer
        root = FindRoot()
        Test("numbers only: NormalInterval", AddressOf NumbersOnly)
        Test("Single: NormalInterval", AddressOf SingleForm)
        Test("structure: PcFoster with an Encounter", AddressOf StructureForm)
        Test("array: PcFosterPropagate", AddressOf ArrayForm)
        Test("measured number: PcFoster with a standard deviation", AddressOf MeasuredForm)
        Test("rejected input: kind and field", AddressOf Rejected)
        Test("function names of the page exist in the assembly", AddressOf PageNames)
        If failures.Count > 0 Then
            Console.WriteLine(failures.Count.ToString(CultureInfo.InvariantCulture) & " test(s) failed")
            Return 1
        End If
        Console.WriteLine("all tests passed")
        Return 0
    End Function
End Module
