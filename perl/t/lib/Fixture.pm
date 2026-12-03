package Fixture;

use strict;
use warnings;
use Carp qw(croak);
use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(read_fixture parse_args parse_number close_enough);

sub parse_number {
    my ($text) = @_;
    return undef if $text eq q{-};
    return 9**9**9      if $text =~ m{ \A \+? inf \z }xmsi;
    return -( 9**9**9 ) if $text =~ m{ \A - inf \z }xmsi;
    return 9**9**9 - 9**9**9 if $text =~ m{ \A nan \z }xmsi;
    return $text;
}

sub read_fixture {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot open $path: $!";
    my ( @columns, @rows );
    while ( my $line = <$fh> ) {
        chomp $line;
        next if $line =~ m{ \A \# }xms || $line eq q{};
        my @fields = split m{ \t }xms, $line, -1;
        if ( !@columns ) {
            @columns = @fields;
            next;
        }
        my %row;
        @row{@columns} = @fields;
        push @rows, \%row;
    }
    close $fh or croak "Cannot close $path: $!";
    return \@rows;
}

sub parse_args {
    my ($text) = @_;
    my %arg = map { my ( $k, $v ) = split m{ = }xms, $_, 2; ( $k => $v ) } split m{ ; }xms, $text;
    return \%arg;
}

sub close_enough {
    my ( $got, $want, %tol ) = @_;
    my $abs = $tol{abs} // 0;
    my $rel = $tol{rel} // 0;
    return 1 if $got == $want;
    return 0 if $got != $got || $want != $want;
    my $diff = abs( $got - $want );
    return $diff <= $abs || $diff <= $rel * abs($want) ? 1 : 0;
}

1;

__END__

=head1 NAME

Fixture - Fixture reader for the Perl tests

=head1 SYNOPSIS

    use Fixture qw(read_fixture parse_args close_enough);
    my $rows = read_fixture('tests/fixtures/values.tsv');

=head1 DESCRIPTION

Reads a tab-separated fixture: lines that start with C<#> are skipped, the
first other line names the columns. Rows are hash refs.

=head1 FUNCTIONS

=head2 read_fixture

Returns an array ref of row hash refs.

=head2 parse_args

Splits C<k=v;k2=v2> into a hash ref.

=head2 parse_number

C<-> gives undef; C<nan> and C<inf> parse; other text is returned as is.

=head2 close_enough

Compares two numbers with the options C<abs> and C<rel>.

=cut
